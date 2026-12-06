use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::ToSpan;
use laravel::url;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::Value;

use crate::http::handlers::downloads;
use crate::models::{
    ArgumentGrade, AuditLog, BankWeights, EssayGrade, ExamSchedule, Question, QuestionBank,
    QuestionOption, Student, StudentAnswer, StudentExam, User, question_type,
};
use crate::services::excel::read_sheet_rows;
use crate::services::excel_export::EssayTemplateRow;
use crate::services::scoring::{recalculate_exam_results, strip_html_plain};

#[laravel::query]
pub struct GradingFilters {
    pub kind: Option<String>,
    pub status: Option<String>,
    pub q: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveGradeInput {
    #[validate(required)]
    pub point: f64,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ImportGradesInput {
    #[validate(required, extensions("xlsx", "xls"), max_kilobytes(10240))]
    pub file: UploadedFile,
}

#[derive(Debug, db::FromRow)]
struct CorrectorSubjectRow {
    subject_id: Uuid,
}

#[derive(Serialize)]
struct GradingBankSummaryDto {
    id: Uuid,
    code: String,
    subject_name: String,
    author_name: String,
    essay_questions: usize,
    argument_questions: usize,
    total_answers: usize,
    graded_answers: usize,
    pending_answers: usize,
    template_download_url: String,
}

#[derive(Serialize)]
pub struct GradingAnswerItemDto {
    answer_id: Uuid,
    student_exam_id: Uuid,
    student_id: Uuid,
    exam_number: String,
    student_name: String,
    schedule_alias: String,
    question_id: Uuid,
    question_type: i8,
    question_type_label: String,
    is_rtl: bool,
    prompt_html: String,
    reference_html: Option<String>,
    student_answer_display: String,
    chosen_option_label: Option<String>,
    argument_text: Option<String>,
    current_point: Option<f64>,
    is_graded: bool,
}

pub async fn corrector_subject_ids(user: &User) -> laravel::Result<HashSet<Uuid>> {
    let uid = user.id;
    let rows = db::query!(
        "SELECT subject_id FROM subject_correctors WHERE user_id = {uid}"
    )
    .select_as::<CorrectorSubjectRow>()
    .await?;
    Ok(rows.into_iter().map(|r| r.subject_id).collect())
}

pub async fn can_grade_bank(user: &User, bank: &QuestionBank) -> laravel::Result<bool> {
    if !user.is_active || user.deleted_at.is_some() || bank.deleted_at.is_some() {
        return Ok(false);
    }
    if user.role.is_admin() {
        return Ok(true);
    }
    if !user.role.can_author() {
        return Ok(false);
    }
    if bank.author_id == user.id {
        return Ok(true);
    }
    let subj_ids = corrector_subject_ids(user).await?;
    Ok(subj_ids.contains(&bank.subject_id))
}

pub fn extract_subjective_answer_text(
    qtype: i8,
    options: &[QuestionOption],
    raw_payload: Option<&str>,
) -> (Option<String>, Option<String>, String) {
    let Some(raw) = raw_payload.map(str::trim).filter(|s| !s.is_empty()) else {
        return (None, None, String::new());
    };
    let Ok(val) = serde_json::from_str::<Value>(raw) else {
        return (None, None, String::new());
    };

    if qtype == question_type::AGREE_DISAGREE {
        let opt_label = val
            .get("option_id")
            .and_then(Value::as_str)
            .and_then(|s| s.parse::<Uuid>().ok())
            .and_then(|oid| options.iter().find(|o| o.id == oid))
            .map(|o| strip_html_plain(&o.option_html));
        let arg = val
            .get("argument")
            .and_then(Value::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(str::to_owned);

        let combined = match (&opt_label, &arg) {
            (Some(o), Some(a)) => format!("[{o}] {a}"),
            (Some(o), None) => format!("[{o}]"),
            (None, Some(a)) => a.clone(),
            (None, None) => String::new(),
        };
        (opt_label, arg, combined)
    } else {
        let text = val
            .get("text")
            .and_then(Value::as_str)
            .map(str::trim)
            .unwrap_or_default()
            .to_owned();
        (None, Some(text.clone()), text)
    }
}

pub async fn build_template_rows(bank_id: Uuid) -> laravel::Result<Vec<EssayTemplateRow>> {
    let answers = StudentAnswer::query()
        .filter(StudentAnswer::question_bank_id.eq(bank_id))
        .filter(StudentAnswer::deleted_at.is_null())
        .with(StudentAnswer::question.with(Question::options.query(|o| {
            o.filter(QuestionOption::deleted_at.is_null())
        })))
        .order_by(StudentAnswer::student_id.asc())
        .order_by(StudentAnswer::display_order.asc())
        .get()
        .await?;

    let subjective: Vec<&StudentAnswer> = answers
        .iter()
        .filter(|a| {
            let qt = a.question.question_type;
            a.question.deleted_at.is_none()
                && (qt == question_type::ESSAY || qt == question_type::AGREE_DISAGREE)
        })
        .collect();

    if subjective.is_empty() {
        return Ok(Vec::new());
    }

    let student_ids: Vec<Uuid> = subjective.iter().map(|a| a.student_id).collect();
    let students: HashMap<Uuid, Student> = Student::query()
        .filter(Student::id.is_in(&student_ids))
        .get()
        .await?
        .into_iter()
        .map(|s| (s.id, s))
        .collect();

    let essay_map: HashMap<Uuid, f64> = EssayGrade::query()
        .filter(EssayGrade::question_bank_id.eq(bank_id))
        .filter(EssayGrade::deleted_at.is_null())
        .get()
        .await?
        .into_iter()
        .map(|g| (g.student_answer_id, g.point))
        .collect();

    let arg_map: HashMap<Uuid, f64> = ArgumentGrade::query()
        .filter(ArgumentGrade::question_bank_id.eq(bank_id))
        .filter(ArgumentGrade::deleted_at.is_null())
        .get()
        .await?
        .into_iter()
        .map(|g| (g.student_answer_id, g.point))
        .collect();

    let mut rows = Vec::with_capacity(subjective.len());
    for ans in subjective {
        let q = &*ans.question;
        let stu = students.get(&ans.student_id);
        let (_, _, answer_text) =
            extract_subjective_answer_text(q.question_type, &q.options, ans.answer_payload.as_deref());
        let (kind_label, current_point) = if q.question_type == question_type::AGREE_DISAGREE {
            ("ARGUMEN".to_owned(), arg_map.get(&ans.id).copied())
        } else {
            ("ESAI".to_owned(), essay_map.get(&ans.id).copied())
        };

        rows.push(EssayTemplateRow {
            answer_id: ans.id.to_string(),
            question_kind: kind_label,
            exam_number: stu.map_or_else(|| "-".to_owned(), |s| s.exam_number.clone()),
            student_name: stu.map_or_else(|| "-".to_owned(), |s| s.name.clone()),
            question_text: strip_html_plain(&q.prompt_html),
            student_answer_text: answer_text,
            current_point,
        });
    }

    Ok(rows)
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let subj_corrector = corrector_subject_ids(&user).await?;

    let all_banks = QuestionBank::query()
        .filter(QuestionBank::deleted_at.is_null())
        .with((QuestionBank::subject, QuestionBank::author))
        .order_by(QuestionBank::code.asc())
        .get()
        .await?;

    let accessible: Vec<&QuestionBank> = all_banks
        .iter()
        .filter(|b| {
            user.role.is_admin()
                || b.author_id == user.id
                || subj_corrector.contains(&b.subject_id)
        })
        .collect();

    let bank_ids: Vec<Uuid> = accessible.iter().map(|b| b.id).collect();
    let mut essay_q_counts: HashMap<Uuid, usize> = HashMap::new();
    let mut arg_q_counts: HashMap<Uuid, usize> = HashMap::new();
    let mut subj_ans_counts: HashMap<Uuid, usize> = HashMap::new();
    let mut graded_counts: HashMap<Uuid, usize> = HashMap::new();

    if !bank_ids.is_empty() {
        let subj_questions = Question::query()
            .filter(Question::question_bank_id.is_in(&bank_ids))
            .filter(Question::deleted_at.is_null())
            .filter(Question::question_type.is_in([question_type::ESSAY, question_type::AGREE_DISAGREE]))
            .get()
            .await?;

        let mut subj_q_ids = Vec::with_capacity(subj_questions.len());
        for q in &subj_questions {
            subj_q_ids.push(q.id);
            if q.question_type == question_type::ESSAY {
                *essay_q_counts.entry(q.question_bank_id).or_insert(0) += 1;
            } else {
                *arg_q_counts.entry(q.question_bank_id).or_insert(0) += 1;
            }
        }

        if !subj_q_ids.is_empty() {
            let answers = StudentAnswer::query()
                .filter(StudentAnswer::question_bank_id.is_in(&bank_ids))
                .filter(StudentAnswer::question_id.is_in(&subj_q_ids))
                .filter(StudentAnswer::deleted_at.is_null())
                .get()
                .await?;
            for ans in &answers {
                *subj_ans_counts.entry(ans.question_bank_id).or_insert(0) += 1;
            }

            let e_grades = EssayGrade::query()
                .filter(EssayGrade::question_bank_id.is_in(&bank_ids))
                .filter(EssayGrade::deleted_at.is_null())
                .get()
                .await?;
            let a_grades = ArgumentGrade::query()
                .filter(ArgumentGrade::question_bank_id.is_in(&bank_ids))
                .filter(ArgumentGrade::deleted_at.is_null())
                .get()
                .await?;

            for g in e_grades {
                *graded_counts.entry(g.question_bank_id).or_insert(0) += 1;
            }
            for g in a_grades {
                *graded_counts.entry(g.question_bank_id).or_insert(0) += 1;
            }
        }
    }

    let mut items = Vec::new();
    let mut total_answers = 0usize;
    let mut total_pending = 0usize;

    for bank in accessible {
        let eq = essay_q_counts.get(&bank.id).copied().unwrap_or(0);
        let aq = arg_q_counts.get(&bank.id).copied().unwrap_or(0);
        let tot = subj_ans_counts.get(&bank.id).copied().unwrap_or(0);
        if eq == 0 && aq == 0 && tot == 0 {
            continue;
        }
        let graded = graded_counts.get(&bank.id).copied().unwrap_or(0).min(tot);
        let pending = tot.saturating_sub(graded);
        total_answers += tot;
        total_pending += pending;

        let template_url = url::temporary_signed_route(downloads::essay_template, 5.minutes(), bank)?;

        items.push(GradingBankSummaryDto {
            id: bank.id,
            code: bank.code.clone(),
            subject_name: bank.subject.name.clone(),
            author_name: bank.author.name.clone(),
            essay_questions: eq,
            argument_questions: aq,
            total_answers: tot,
            graded_answers: graded,
            pending_answers: pending,
            template_download_url: template_url,
        });
    }

    let total_banks = items.len();
    Ok(inertia::render(
        "Grading/Index",
        props! {
            banks => items,
            summary => serde_json::json!({
                "total_banks": total_banks,
                "total_answers": total_answers,
                "pending_answers": total_pending,
            }),
        },
    ))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    question_bank: QuestionBank,
    Query(filters): Query<GradingFilters>,
) -> laravel::Result<Page> {
    laravel::abort_unless(can_grade_bank(&user, &question_bank).await?, 403)?;

    let bank = QuestionBank::query()
        .filter(QuestionBank::id.eq(question_bank.id))
        .with(QuestionBank::subject)
        .first()
        .await?
        .or_abort(404)?;

    let answers = StudentAnswer::query()
        .filter(StudentAnswer::question_bank_id.eq(bank.id))
        .filter(StudentAnswer::deleted_at.is_null())
        .with(StudentAnswer::question.with(Question::options.query(|o| {
            o.filter(QuestionOption::deleted_at.is_null())
                .order_by(QuestionOption::sort_order.asc())
        })))
        .order_by(StudentAnswer::student_id.asc())
        .order_by(StudentAnswer::display_order.asc())
        .get()
        .await?;

    let subjective: Vec<&StudentAnswer> = answers
        .iter()
        .filter(|a| {
            let qt = a.question.question_type;
            a.question.deleted_at.is_none()
                && (qt == question_type::ESSAY || qt == question_type::AGREE_DISAGREE)
        })
        .collect();

    let student_ids: Vec<Uuid> = subjective.iter().map(|a| a.student_id).collect();
    let schedule_ids: Vec<Uuid> = subjective.iter().map(|a| a.schedule_id).collect();

    let students: HashMap<Uuid, Student> = if student_ids.is_empty() {
        HashMap::new()
    } else {
        Student::query()
            .filter(Student::id.is_in(&student_ids))
            .get()
            .await?
            .into_iter()
            .map(|s| (s.id, s))
            .collect()
    };

    let schedules: HashMap<Uuid, ExamSchedule> = if schedule_ids.is_empty() {
        HashMap::new()
    } else {
        ExamSchedule::query()
            .filter(ExamSchedule::id.is_in(&schedule_ids))
            .get()
            .await?
            .into_iter()
            .map(|s| (s.id, s))
            .collect()
    };

    let essay_grades: HashMap<Uuid, f64> = EssayGrade::query()
        .filter(EssayGrade::question_bank_id.eq(bank.id))
        .filter(EssayGrade::deleted_at.is_null())
        .get()
        .await?
        .into_iter()
        .map(|g| (g.student_answer_id, g.point))
        .collect();

    let arg_grades: HashMap<Uuid, f64> = ArgumentGrade::query()
        .filter(ArgumentGrade::question_bank_id.eq(bank.id))
        .filter(ArgumentGrade::deleted_at.is_null())
        .get()
        .await?
        .into_iter()
        .map(|g| (g.student_answer_id, g.point))
        .collect();

    let kind_filter = filters.kind.as_deref().unwrap_or("all");
    let status_filter = filters.status.as_deref().unwrap_or("all");
    let search_q = filters
        .q
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_ascii_lowercase();

    let total_count = subjective.len();
    let mut graded_count = 0usize;
    let mut items = Vec::new();

    for ans in subjective {
        let q = &*ans.question;
        let current_point = if q.question_type == question_type::AGREE_DISAGREE {
            arg_grades.get(&ans.id).copied()
        } else {
            essay_grades.get(&ans.id).copied()
        };
        let is_graded = current_point.is_some();
        if is_graded {
            graded_count += 1;
        }

        if kind_filter == "essay" && q.question_type != question_type::ESSAY {
            continue;
        }
        if kind_filter == "argument" && q.question_type != question_type::AGREE_DISAGREE {
            continue;
        }
        if status_filter == "pending" && is_graded {
            continue;
        }
        if status_filter == "graded" && !is_graded {
            continue;
        }

        let stu = students.get(&ans.student_id);
        let sched = schedules.get(&ans.schedule_id);
        let exam_number = stu.map_or_else(|| "-".to_owned(), |s| s.exam_number.clone());
        let student_name = stu.map_or_else(|| "-".to_owned(), |s| s.name.clone());

        if !search_q.is_empty()
            && !exam_number.to_ascii_lowercase().contains(&search_q)
            && !student_name.to_ascii_lowercase().contains(&search_q)
        {
            continue;
        }

        let (chosen_option_label, argument_text, combined) =
            extract_subjective_answer_text(q.question_type, &q.options, ans.answer_payload.as_deref());

        items.push(GradingAnswerItemDto {
            answer_id: ans.id,
            student_exam_id: ans.student_exam_id,
            student_id: ans.student_id,
            exam_number,
            student_name,
            schedule_alias: sched.map_or_else(|| "-".to_owned(), |s| s.alias.clone()),
            question_id: q.id,
            question_type: q.question_type,
            question_type_label: question_type::label(q.question_type).to_owned(),
            is_rtl: q.is_rtl,
            prompt_html: q.prompt_html.clone(),
            reference_html: q.reference_html.clone(),
            student_answer_display: combined,
            chosen_option_label,
            argument_text,
            current_point,
            is_graded,
        });
    }

    let template_url = url::temporary_signed_route(downloads::essay_template, 5.minutes(), &bank)?;
    let weights = BankWeights::from_value(&bank.weights_json);

    Ok(inertia::render(
        "Grading/BankGrading",
        props! {
            bank => serde_json::json!({
                "id": bank.id,
                "code": bank.code,
                "subject_name": bank.subject.name,
                "essay_weight": weights.esay,
                "argument_weight": weights.setuju_tidak,
            }),
            items => items,
            templateDownloadUrl => template_url,
            stats => serde_json::json!({
                "total": total_count,
                "graded": graded_count,
                "pending": total_count.saturating_sub(graded_count),
            }),
            filters => serde_json::json!({
                "kind": kind_filter,
                "status": status_filter,
                "q": filters.q.unwrap_or_default(),
            }),
        },
    ))
}

async fn upsert_subjective_grade(
    ans: &StudentAnswer,
    qtype: i8,
    corrector_id: Uuid,
    point: f64,
) -> laravel::Result<()> {
    let rounded = (point * 100.0).round() / 100.0;
    if qtype == question_type::AGREE_DISAGREE {
        if let Some(mut existing) = ArgumentGrade::query()
            .filter(ArgumentGrade::student_answer_id.eq(ans.id))
            .first()
            .await?
        {
            update!(existing {
                corrected_by: corrector_id,
                point: rounded,
                deleted_at: None::<laravel::time::Timestamp>,
                deleted_by: None::<Uuid>,
            })
            .await?;
        } else {
            create!(ArgumentGrade {
                question_bank_id: ans.question_bank_id,
                student_id: ans.student_id,
                student_answer_id: ans.id,
                corrected_by: corrector_id,
                point: rounded,
            })
            .await?;
        }
    } else if let Some(mut existing) = EssayGrade::query()
        .filter(EssayGrade::student_answer_id.eq(ans.id))
        .first()
        .await?
    {
        update!(existing {
            corrected_by: corrector_id,
            point: rounded,
            deleted_at: None::<laravel::time::Timestamp>,
            deleted_by: None::<Uuid>,
        })
        .await?;
    } else {
        create!(EssayGrade {
            question_bank_id: ans.question_bank_id,
            student_id: ans.student_id,
            student_answer_id: ans.id,
            corrected_by: corrector_id,
            point: rounded,
        })
        .await?;
    }
    Ok(())
}

pub async fn save_grade(
    Authenticated(user): Authenticated<User>,
    student_answer: StudentAnswer,
    Valid(form): Valid<SaveGradeInput>,
) -> laravel::Result<Redirect> {
    if !form.point.is_finite() || !(0.0..=100.0).contains(&form.point) {
        invalid!(point => "Nilai koreksi harus antara 0 hingga 100.");
    }

    let bank = QuestionBank::query()
        .filter(QuestionBank::id.eq(student_answer.question_bank_id))
        .first()
        .await?
        .or_abort(404)?;
    laravel::abort_unless(can_grade_bank(&user, &bank).await?, 403)?;

    let question = Question::query()
        .filter(Question::id.eq(student_answer.question_id))
        .first()
        .await?
        .or_abort(404)?;

    if question.question_type != question_type::ESSAY
        && question.question_type != question_type::AGREE_DISAGREE
    {
        invalid!(point => "Hanya soal bertipe Esai atau Setuju/Tidak + Argumen yang dapat dinilai manual.");
    }

    upsert_subjective_grade(&student_answer, question.question_type, user.id, form.point).await?;

    let student_exam = StudentExam::query()
        .filter(StudentExam::id.eq(student_answer.student_exam_id))
        .first()
        .await?
        .or_abort(404)?;
    recalculate_exam_results(&student_exam).await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "grading.score_updated",
        "student_answers",
        Some(student_answer.id.to_string()),
        Some(serde_json::json!({
            "question_bank_id": bank.id,
            "student_id": student_answer.student_id,
            "question_type": question.question_type,
            "point": form.point,
        })),
        None,
    )
    .await?;

    Ok(Redirect::back().with(
        "status",
        "Nilai tersimpan dan total nilai peserta otomatis dihitung ulang.",
    ))
}

pub async fn import_excel(
    Authenticated(user): Authenticated<User>,
    question_bank: QuestionBank,
    Valid(form): Valid<ImportGradesInput>,
) -> laravel::Result<Redirect> {
    laravel::abort_unless(can_grade_bank(&user, &question_bank).await?, 403)?;

    let bytes = form.file.bytes().await?;
    let rows = read_sheet_rows(&bytes)?;
    if rows.is_empty() {
        invalid!(file => "File Excel kosong atau tidak memiliki baris nilai.");
    }

    let bank_answers: HashMap<Uuid, StudentAnswer> = StudentAnswer::query()
        .filter(StudentAnswer::question_bank_id.eq(question_bank.id))
        .filter(StudentAnswer::deleted_at.is_null())
        .with(StudentAnswer::question)
        .get()
        .await?
        .into_iter()
        .map(|a| (a.id, a))
        .collect();

    let mut updated_count = 0usize;
    let mut skipped_count = 0usize;
    let mut affected_exam_ids: HashSet<Uuid> = HashSet::new();

    for row in &rows {
        let Some(ans_id) = row.first().and_then(|s| s.trim().parse::<Uuid>().ok()) else {
            skipped_count += 1;
            continue;
        };

        let raw_score = row
            .get(7)
            .map(String::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty());

        let Some(score_str) = raw_score else {
            skipped_count += 1;
            continue;
        };

        let Ok(point) = score_str.replace(',', ".").parse::<f64>() else {
            skipped_count += 1;
            continue;
        };
        if !point.is_finite() || !(0.0..=100.0).contains(&point) {
            skipped_count += 1;
            continue;
        }

        let Some(ans) = bank_answers.get(&ans_id) else {
            skipped_count += 1;
            continue;
        };

        let qtype = ans.question.question_type;
        if qtype != question_type::ESSAY && qtype != question_type::AGREE_DISAGREE {
            skipped_count += 1;
            continue;
        }

        upsert_subjective_grade(ans, qtype, user.id, point).await?;
        affected_exam_ids.insert(ans.student_exam_id);
        updated_count += 1;
    }

    if !affected_exam_ids.is_empty() {
        let ids: Vec<Uuid> = affected_exam_ids.into_iter().collect();
        let exams = StudentExam::query()
            .filter(StudentExam::id.is_in(&ids))
            .get()
            .await?;
        for exam in &exams {
            recalculate_exam_results(exam).await?;
        }
    }

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "grading.import_excel",
        "question_banks",
        Some(question_bank.id.to_string()),
        Some(serde_json::json!({
            "updated": updated_count,
            "skipped": skipped_count,
        })),
        None,
    )
    .await?;

    Ok(Redirect::back().with(
        "status",
        format!("Import nilai Excel selesai: {updated_count} jawaban dinilai, {skipped_count} baris dilewati."),
    ))
}
