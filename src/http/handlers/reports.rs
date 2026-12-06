use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::ToSpan;
use laravel::url;
use serde::Serialize;

use crate::http::handlers::downloads;
use crate::http::handlers::grading::{can_grade_bank, corrector_subject_ids};
use crate::models::{
    ArgumentGrade, EssayGrade, ExamEvent, ExamResult, ExamSchedule, GroupMember, Question,
    QuestionBank, Student, StudentAnswer, StudentExam, StudentExamStatus, StudentStatus, User,
    UserRole, question_type,
};
use crate::services::excel_export::{
    CapaianRow, LedgerColumn, LedgerStudentRow, ScheduleResultExportRow,
};
use crate::services::pdf_export::{AbsensiRow, BeritaAcaraScheduleRow};
use crate::services::scoring::strip_html_plain;

#[laravel::query]
pub struct ScheduleReportFilters {
    pub question_bank_id: Option<Uuid>,
    pub q: Option<String>,
}

#[laravel::query]
pub struct ItemAnalysisFilters {
    pub schedule_id: Option<Uuid>,
}

#[derive(Debug, db::FromRow)]
struct SessionAssignRow {
    student_id: Uuid,
    session_number: i8,
}

#[derive(Serialize)]
struct ReportEventSummaryDto {
    id: Uuid,
    name: String,
    schedule_count: usize,
    ledger_excel_url: String,
    berita_acara_pdf_url: Option<String>,
}

#[derive(Serialize)]
struct ReportScheduleSummaryDto {
    id: Uuid,
    alias: String,
    event_name: Option<String>,
    exam_date: String,
    start_time: String,
    active_session: i8,
    results_excel_url: String,
    absensi_pdf_url: Option<String>,
}

#[derive(Serialize)]
struct ReportBankSummaryDto {
    id: Uuid,
    code: String,
    subject_name: String,
    total_questions: usize,
}

#[derive(Serialize)]
struct ScheduleResultRowDto {
    id: Uuid,
    exam_number: String,
    student_name: String,
    department_name: String,
    bank_id: Uuid,
    bank_code: String,
    pg_correct: i32,
    pg_wrong: i32,
    pg_complex_correct: i32,
    pg_complex_wrong: i32,
    listening_correct: i32,
    listening_wrong: i32,
    short_answer_correct: i32,
    short_answer_wrong: i32,
    matching_correct: i32,
    matching_wrong: i32,
    ordering_correct: i32,
    ordering_wrong: i32,
    true_false_correct: i32,
    true_false_wrong: i32,
    essay_score: f64,
    argument_score: f64,
    unanswered_count: i32,
    total_score: f64,
}

#[derive(Serialize)]
pub struct ItemAnalysisRowDto {
    number: usize,
    question_id: Uuid,
    question_type: i8,
    question_type_label: String,
    is_rtl: bool,
    prompt_preview: String,
    prompt_html: String,
    answered_count: usize,
    correct_count: usize,
    wrong_count: usize,
    unanswered_count: usize,
    total_attempts: usize,
    pass_rate: f64,
    difficulty: String,
    avg_subjective_score: Option<f64>,
}

pub fn classify_difficulty(qtype: i8, pass_rate: f64, total_attempts: usize) -> String {
    if qtype == question_type::ESSAY || qtype == question_type::AGREE_DISAGREE {
        return "Subjektif".to_owned();
    }
    if total_attempts == 0 {
        return "Belum Diujikan".to_owned();
    }
    if pass_rate > 70.0 {
        "Mudah".to_owned()
    } else if pass_rate >= 30.0 {
        "Sedang".to_owned()
    } else {
        "Sukar".to_owned()
    }
}

pub async fn build_schedule_results_export(
    user: &User,
    schedule: &ExamSchedule,
) -> laravel::Result<Vec<ScheduleResultExportRow>> {
    let corrector_subjects = corrector_subject_ids(user).await?;

    let results = ExamResult::query()
        .filter(ExamResult::schedule_id.eq(schedule.id))
        .filter(ExamResult::deleted_at.is_null())
        .with((
            ExamResult::student.with(Student::department),
            ExamResult::question_bank,
        ))
        .order_by(ExamResult::total_score.desc())
        .get()
        .await?;

    let mut rows = Vec::new();
    for res in results {
        let bank = &*res.question_bank;
        if user.role == crate::models::UserRole::Guru
            && bank.author_id != user.id
            && !corrector_subjects.contains(&bank.subject_id)
        {
            continue;
        }
        let stu = &*res.student;
        rows.push(ScheduleResultExportRow {
            exam_number: stu.exam_number.clone(),
            student_name: stu.name.clone(),
            department_name: stu.department.name.clone(),
            bank_code: bank.code.clone(),
            pg_correct: res.pg_correct,
            pg_wrong: res.pg_wrong,
            pg_complex_correct: res.pg_complex_correct,
            pg_complex_wrong: res.pg_complex_wrong,
            listening_correct: res.listening_correct,
            listening_wrong: res.listening_wrong,
            short_answer_correct: res.short_answer_correct,
            short_answer_wrong: res.short_answer_wrong,
            matching_correct: res.matching_correct,
            matching_wrong: res.matching_wrong,
            ordering_correct: res.ordering_correct,
            ordering_wrong: res.ordering_wrong,
            true_false_correct: res.true_false_correct,
            true_false_wrong: res.true_false_wrong,
            essay_score: res.essay_score,
            argument_score: res.argument_score,
            unanswered_count: res.unanswered_count,
            total_score: res.total_score,
        });
    }

    Ok(rows)
}

pub async fn build_capaian_export(
    schedule: &ExamSchedule,
    bank: &QuestionBank,
) -> laravel::Result<(Vec<String>, Vec<CapaianRow>)> {
    let questions = Question::query()
        .filter(Question::question_bank_id.eq(bank.id))
        .filter(Question::deleted_at.is_null())
        .order_by(Question::created_at.asc())
        .order_by(Question::id.asc())
        .get()
        .await?;

    let labels: Vec<String> = (1..=questions.len()).map(|i| format!("S{i}")).collect();
    let q_index: HashMap<Uuid, (usize, i8)> = questions
        .iter()
        .enumerate()
        .map(|(i, q)| (q.id, (i, q.question_type)))
        .collect();

    let results = ExamResult::query()
        .filter(ExamResult::schedule_id.eq(schedule.id))
        .filter(ExamResult::question_bank_id.eq(bank.id))
        .filter(ExamResult::deleted_at.is_null())
        .with(ExamResult::student.with(Student::department))
        .order_by(ExamResult::total_score.desc())
        .get()
        .await?;

    let answers = StudentAnswer::query()
        .filter(StudentAnswer::schedule_id.eq(schedule.id))
        .filter(StudentAnswer::question_bank_id.eq(bank.id))
        .filter(StudentAnswer::deleted_at.is_null())
        .get()
        .await?;

    let mut ans_by_student: HashMap<Uuid, Vec<&StudentAnswer>> = HashMap::new();
    for ans in &answers {
        ans_by_student.entry(ans.student_id).or_default().push(ans);
    }

    let mut rows = Vec::with_capacity(results.len());
    for res in results {
        let mut marks = vec!["-".to_owned(); questions.len()];
        let mut total_correct = 0usize;
        if let Some(stu_answers) = ans_by_student.get(&res.student_id) {
            for ans in stu_answers {
                if let Some(&(idx, qt)) = q_index.get(&ans.question_id) {
                    if qt == question_type::ESSAY || qt == question_type::AGREE_DISAGREE {
                        marks[idx] = if ans.is_answered { "S".to_owned() } else { "-".to_owned() };
                    } else if !ans.is_answered {
                        marks[idx] = "-".to_owned();
                    } else if ans.is_correct {
                        marks[idx] = "1".to_owned();
                        total_correct += 1;
                    } else {
                        marks[idx] = "0".to_owned();
                    }
                }
            }
        }
        let stu = &*res.student;
        rows.push(CapaianRow {
            exam_number: stu.exam_number.clone(),
            student_name: stu.name.clone(),
            department_name: stu.department.name.clone(),
            item_marks: marks,
            total_correct,
            total_score: res.total_score,
        });
    }

    Ok((labels, rows))
}

pub async fn build_event_ledger_data(
    user: &User,
    event: &ExamEvent,
) -> laravel::Result<(Vec<LedgerColumn>, Vec<LedgerStudentRow>)> {
    let mut schedules = ExamSchedule::query()
        .filter(ExamSchedule::event_id.eq(event.id))
        .filter(ExamSchedule::deleted_at.is_null())
        .with(ExamSchedule::question_banks)
        .order_by(ExamSchedule::exam_date.asc())
        .order_by(ExamSchedule::start_time.asc())
        .get()
        .await?;

    if schedules.is_empty() {
        return Ok((Vec::new(), Vec::new()));
    }

    let sched_ids: Vec<Uuid> = schedules.iter().map(|s| s.id).collect();
    let mut results = ExamResult::query()
        .filter(ExamResult::schedule_id.is_in(&sched_ids))
        .filter(ExamResult::deleted_at.is_null())
        .with((
            ExamResult::student.with(Student::department),
            ExamResult::question_bank,
        ))
        .get()
        .await?;

    if user.role == UserRole::Guru {
        let allowed_subjects = corrector_subject_ids(user).await?;
        let bank_allowed = |bank: &QuestionBank| {
            bank.author_id == user.id || allowed_subjects.contains(&bank.subject_id)
        };

        results.retain(|res| bank_allowed(&res.question_bank));
        let result_sched_ids: HashSet<Uuid> = results.iter().map(|r| r.schedule_id).collect();
        schedules.retain(|s| {
            s.question_banks.iter().any(&bank_allowed) || result_sched_ids.contains(&s.id)
        });
    }

    let columns: Vec<LedgerColumn> = schedules
        .iter()
        .map(|s| LedgerColumn {
            schedule_id: s.id.to_string(),
            label: s.alias.clone(),
        })
        .collect();

    if schedules.is_empty() {
        return Ok((columns, Vec::new()));
    }

    // Rata-rata per (student_id, schedule_id) jika satu jadwal memiliki >1 bank
    let mut by_student: HashMap<Uuid, (Student, HashMap<Uuid, Vec<f64>>)> = HashMap::new();
    for res in results {
        let entry = by_student
            .entry(res.student_id)
            .or_insert_with(|| ((*res.student).clone(), HashMap::new()));
        entry.1.entry(res.schedule_id).or_default().push(res.total_score);
    }

    let mut rows: Vec<LedgerStudentRow> = by_student
        .into_values()
        .map(|(stu, sched_scores)| {
            let mut scores = Vec::with_capacity(schedules.len());
            let mut sum = 0.0_f64;
            let mut count = 0usize;

            for sched in &schedules {
                if let Some(vals) = sched_scores.get(&sched.id) {
                    let avg = vals.iter().sum::<f64>() / vals.len() as f64;
                    let rounded = (avg * 100.0).round() / 100.0;
                    sum += rounded;
                    count += 1;
                    scores.push(Some(rounded));
                } else {
                    scores.push(None);
                }
            }

            let average_score = if count > 0 {
                ((sum / count as f64) * 100.0).round() / 100.0
            } else {
                0.0
            };

            LedgerStudentRow {
                exam_number: stu.exam_number,
                student_name: stu.name,
                department_name: stu.department.name.clone(),
                scores,
                average_score,
            }
        })
        .collect();

    rows.sort_by(|a, b| a.exam_number.cmp(&b.exam_number));
    Ok((columns, rows))
}

pub async fn build_absensi_rows(
    schedule: &ExamSchedule,
    session_filter: Option<i8>,
) -> laravel::Result<(String, Vec<AbsensiRow>)> {
    let full = ExamSchedule::query()
        .filter(ExamSchedule::id.eq(schedule.id))
        .with(ExamSchedule::groups)
        .first()
        .await?
        .or_abort(404)?;

    let sched_id = full.id;
    let assigned = db::query!(
        "SELECT student_id, session_number FROM schedule_session_students WHERE schedule_id = {sched_id}"
    )
    .select_as::<SessionAssignRow>()
    .await?;
    let assigned_map: HashMap<Uuid, i8> = assigned
        .into_iter()
        .map(|r| (r.student_id, r.session_number))
        .collect();

    let students = if full.groups.is_empty() {
        Student::query()
            .filter(Student::deleted_at.is_null())
            .with(Student::department)
            .order_by(Student::exam_number.asc())
            .get()
            .await?
    } else {
        let gids: Vec<Uuid> = full.groups.iter().map(|g| g.id).collect();
        let member_ids: Vec<Uuid> = GroupMember::query()
            .filter(GroupMember::group_id.is_in(&gids))
            .filter(GroupMember::deleted_at.is_null())
            .pluck(GroupMember::student_id)
            .await?;
        if member_ids.is_empty() {
            Vec::new()
        } else {
            Student::query()
                .filter(Student::id.is_in(&member_ids))
                .filter(Student::deleted_at.is_null())
                .with(Student::department)
                .order_by(Student::exam_number.asc())
                .get()
                .await?
        }
    };

    let exams: HashMap<Uuid, StudentExam> = StudentExam::query()
        .filter(StudentExam::schedule_id.eq(full.id))
        .filter(StudentExam::deleted_at.is_null())
        .get()
        .await?
        .into_iter()
        .map(|se| (se.student_id, se))
        .collect();

    let target_session = session_filter.unwrap_or(full.active_session);
    let mut rows = Vec::new();
    for stu in students {
        let stu_session = assigned_map
            .get(&stu.id)
            .copied()
            .unwrap_or(stu.session_number as i8);
        if session_filter.is_some() && stu_session != target_session {
            continue;
        }
        let exam = exams.get(&stu.id);
        let status_label = match exam.map(|e| e.status) {
            Some(StudentExamStatus::Finished) => "Selesai".to_owned(),
            Some(StudentExamStatus::Progress) => "Mengerjakan".to_owned(),
            _ if stu.status == StudentStatus::Suspended => "Terblokir".to_owned(),
            _ => "Hadir / Belum".to_owned(),
        };
        let started_label = exam
            .and_then(|e| e.started_at)
            .map(|t| t.to_string())
            .unwrap_or_else(|| "-".to_owned());

        rows.push(AbsensiRow {
            exam_number: stu.exam_number,
            student_name: stu.name,
            department_name: stu.department.name.clone(),
            status_label,
            started_label,
        });
    }

    let label = if session_filter.is_some() {
        format!("Sesi {target_session}")
    } else {
        "Semua Sesi".to_owned()
    };

    Ok((label, rows))
}

pub async fn build_berita_acara_rows(
    event: &ExamEvent,
) -> laravel::Result<Vec<BeritaAcaraScheduleRow>> {
    let schedules = ExamSchedule::query()
        .filter(ExamSchedule::event_id.eq(event.id))
        .filter(ExamSchedule::deleted_at.is_null())
        .order_by(ExamSchedule::exam_date.asc())
        .order_by(ExamSchedule::start_time.asc())
        .get()
        .await?;

    let mut out = Vec::with_capacity(schedules.len());
    for sched in schedules {
        let exams = StudentExam::query()
            .filter(StudentExam::schedule_id.eq(sched.id))
            .filter(StudentExam::deleted_at.is_null())
            .with(StudentExam::student)
            .get()
            .await?;

        let results = ExamResult::query()
            .filter(ExamResult::schedule_id.eq(sched.id))
            .filter(ExamResult::deleted_at.is_null())
            .get()
            .await?;

        let finished_count = exams
            .iter()
            .filter(|e| e.status == StudentExamStatus::Finished)
            .count();
        let blocked_count = exams
            .iter()
            .filter(|e| e.student.status == StudentStatus::Suspended)
            .count();
        let average_score = if results.is_empty() {
            0.0
        } else {
            results.iter().map(|r| r.total_score).sum::<f64>() / results.len() as f64
        };

        out.push(BeritaAcaraScheduleRow {
            alias: sched.alias,
            exam_date: sched.exam_date.to_string(),
            registered_count: exams.len(),
            finished_count,
            blocked_count,
            average_score,
        });
    }
    Ok(out)
}

pub async fn index(Authenticated(user): Authenticated<User>) -> laravel::Result<Page> {
    let corrector_subjects = corrector_subject_ids(&user).await?;

    let events = ExamEvent::query()
        .filter(ExamEvent::deleted_at.is_null())
        .order_by(ExamEvent::created_at.desc())
        .get()
        .await?;

    let schedules = ExamSchedule::query()
        .filter(ExamSchedule::deleted_at.is_null())
        .with(ExamSchedule::event)
        .order_by(ExamSchedule::exam_date.desc())
        .order_by(ExamSchedule::start_time.asc())
        .get()
        .await?;

    let banks = QuestionBank::query()
        .filter(QuestionBank::deleted_at.is_null())
        .with(QuestionBank::subject)
        .order_by(QuestionBank::code.asc())
        .get()
        .await?;

    let mut event_sched_counts: HashMap<Uuid, usize> = HashMap::new();
    for s in &schedules {
        if let Some(eid) = s.event_id {
            *event_sched_counts.entry(eid).or_insert(0) += 1;
        }
    }

    let can_pdf = user.role.can_proctor();
    let event_dtos: Vec<ReportEventSummaryDto> = events
        .iter()
        .map(|ev| {
            let ledger_excel_url =
                url::temporary_signed_route(downloads::event_ledger_excel, 5.minutes(), ev)?;
            let berita_acara_pdf_url = if can_pdf {
                Some(url::temporary_signed_route(
                    downloads::event_berita_acara_pdf,
                    5.minutes(),
                    ev,
                )?)
            } else {
                None
            };
            Ok::<_, laravel::Error>(ReportEventSummaryDto {
                id: ev.id,
                name: ev.name.clone(),
                schedule_count: event_sched_counts.get(&ev.id).copied().unwrap_or(0),
                ledger_excel_url,
                berita_acara_pdf_url,
            })
        })
        .collect::<laravel::Result<Vec<_>>>()?;

    let schedule_dtos: Vec<ReportScheduleSummaryDto> = schedules
        .iter()
        .map(|s| {
            let results_excel_url =
                url::temporary_signed_route(downloads::schedule_results_excel, 5.minutes(), s)?;
            let absensi_pdf_url = if can_pdf {
                Some(url::temporary_signed_route(
                    downloads::schedule_absensi_pdf,
                    5.minutes(),
                    s,
                )?)
            } else {
                None
            };
            Ok::<_, laravel::Error>(ReportScheduleSummaryDto {
                id: s.id,
                alias: s.alias.clone(),
                event_name: s.event.as_ref().map(|e| e.name.clone()),
                exam_date: s.exam_date.to_string(),
                start_time: s.start_time.strftime("%H:%M").to_string(),
                active_session: s.active_session,
                results_excel_url,
                absensi_pdf_url,
            })
        })
        .collect::<laravel::Result<Vec<_>>>()?;

    let accessible_banks: Vec<&QuestionBank> = banks
        .iter()
        .filter(|b| {
            user.role.is_admin()
                || user.role.can_proctor()
                || b.author_id == user.id
                || corrector_subjects.contains(&b.subject_id)
        })
        .collect();

    let bank_ids: Vec<Uuid> = accessible_banks.iter().map(|b| b.id).collect();
    let mut q_counts: HashMap<Uuid, usize> = HashMap::new();
    if !bank_ids.is_empty() {
        let qs = Question::query()
            .filter(Question::question_bank_id.is_in(&bank_ids))
            .filter(Question::deleted_at.is_null())
            .pluck(Question::question_bank_id)
            .await?;
        for bid in qs {
            *q_counts.entry(bid).or_insert(0) += 1;
        }
    }

    let bank_dtos: Vec<ReportBankSummaryDto> = accessible_banks
        .into_iter()
        .map(|b| ReportBankSummaryDto {
            id: b.id,
            code: b.code.clone(),
            subject_name: b.subject.name.clone(),
            total_questions: q_counts.get(&b.id).copied().unwrap_or(0),
        })
        .collect();

    Ok(inertia::render(
        "Reports/Index",
        props! {
            events => event_dtos,
            schedules => schedule_dtos,
            banks => bank_dtos,
            canPrintPdf => can_pdf,
        },
    ))
}

pub async fn schedule_results(
    Authenticated(user): Authenticated<User>,
    exam_schedule: ExamSchedule,
    Query(filters): Query<ScheduleReportFilters>,
) -> laravel::Result<Page> {
    let full = ExamSchedule::query()
        .filter(ExamSchedule::id.eq(exam_schedule.id))
        .with((
            ExamSchedule::event,
            ExamSchedule::question_banks.query(|qb| {
                qb.filter(QuestionBank::deleted_at.is_null())
                    .with(QuestionBank::subject)
            }),
        ))
        .first()
        .await?
        .or_abort(404)?;

    let corrector_subjects = corrector_subject_ids(&user).await?;

    let results = ExamResult::query()
        .filter(ExamResult::schedule_id.eq(full.id))
        .filter(ExamResult::deleted_at.is_null())
        .with((
            ExamResult::student.with(Student::department),
            ExamResult::question_bank,
        ))
        .order_by(ExamResult::total_score.desc())
        .get()
        .await?;

    let search = filters
        .q
        .as_deref()
        .map(str::trim)
        .unwrap_or_default()
        .to_ascii_lowercase();

    let mut rows = Vec::new();
    let mut sum_score = 0.0_f64;
    let mut max_score = 0.0_f64;
    let mut min_score = 100.0_f64;

    for r in &results {
        let bank = &*r.question_bank;
        if user.role == crate::models::UserRole::Guru
            && bank.author_id != user.id
            && !corrector_subjects.contains(&bank.subject_id)
        {
            continue;
        }
        if let Some(bid) = filters.question_bank_id
            && bank.id != bid
        {
            continue;
        }
        let stu = &*r.student;
        if !search.is_empty()
            && !stu.exam_number.to_ascii_lowercase().contains(&search)
            && !stu.name.to_ascii_lowercase().contains(&search)
        {
            continue;
        }

        sum_score += r.total_score;
        if r.total_score > max_score {
            max_score = r.total_score;
        }
        if r.total_score < min_score {
            min_score = r.total_score;
        }

        rows.push(ScheduleResultRowDto {
            id: r.id,
            exam_number: stu.exam_number.clone(),
            student_name: stu.name.clone(),
            department_name: stu.department.name.clone(),
            bank_id: bank.id,
            bank_code: bank.code.clone(),
            pg_correct: r.pg_correct,
            pg_wrong: r.pg_wrong,
            pg_complex_correct: r.pg_complex_correct,
            pg_complex_wrong: r.pg_complex_wrong,
            listening_correct: r.listening_correct,
            listening_wrong: r.listening_wrong,
            short_answer_correct: r.short_answer_correct,
            short_answer_wrong: r.short_answer_wrong,
            matching_correct: r.matching_correct,
            matching_wrong: r.matching_wrong,
            ordering_correct: r.ordering_correct,
            ordering_wrong: r.ordering_wrong,
            true_false_correct: r.true_false_correct,
            true_false_wrong: r.true_false_wrong,
            essay_score: r.essay_score,
            argument_score: r.argument_score,
            unanswered_count: r.unanswered_count,
            total_score: r.total_score,
        });
    }

    let avg = if rows.is_empty() {
        0.0
    } else {
        ((sum_score / rows.len() as f64) * 100.0).round() / 100.0
    };
    if rows.is_empty() {
        min_score = 0.0;
    }

    let results_excel_url =
        url::temporary_signed_route(downloads::schedule_results_excel, 5.minutes(), &full)?;
    let absensi_pdf_url = if user.role.can_proctor() {
        Some(url::temporary_signed_route(
            downloads::schedule_absensi_pdf,
            5.minutes(),
            &full,
        )?)
    } else {
        None
    };

    let bank_links: Vec<serde_json::Value> = full
        .question_banks
        .iter()
        .filter(|b| {
            user.role != crate::models::UserRole::Guru
                || b.author_id == user.id
                || corrector_subjects.contains(&b.subject_id)
        })
        .map(|b| {
            let capaian_url = url::temporary_signed_route(
                downloads::schedule_capaian_excel,
                5.minutes(),
                (&full, b),
            )?;
            Ok::<_, laravel::Error>(serde_json::json!({
                "id": b.id,
                "code": b.code,
                "subject_name": b.subject.name,
                "capaian_excel_url": capaian_url,
            }))
        })
        .collect::<laravel::Result<Vec<_>>>()?;

    let row_count = rows.len();
    Ok(inertia::render(
        "Reports/ScheduleResults",
        props! {
            schedule => serde_json::json!({
                "id": full.id,
                "alias": full.alias,
                "event_name": full.event.as_ref().map(|e| e.name.clone()),
                "exam_date": full.exam_date.to_string(),
                "start_time": full.start_time.strftime("%H:%M").to_string(),
                "active_session": full.active_session,
            }),
            banks => bank_links,
            rows => rows,
            summary => serde_json::json!({
                "count": row_count,
                "average": avg,
                "highest": max_score,
                "lowest": min_score,
            }),
            exports => serde_json::json!({
                "results_excel_url": results_excel_url,
                "absensi_pdf_url": absensi_pdf_url,
            }),
            filters => serde_json::json!({
                "question_bank_id": filters.question_bank_id,
                "q": filters.q.unwrap_or_default(),
            }),
        },
    ))
}

pub async fn event_ledger(
    Authenticated(user): Authenticated<User>,
    exam_event: ExamEvent,
) -> laravel::Result<Page> {
    let (columns, rows) = build_event_ledger_data(&user, &exam_event).await?;
    let ledger_excel_url =
        url::temporary_signed_route(downloads::event_ledger_excel, 5.minutes(), &exam_event)?;
    let berita_acara_pdf_url = if user.role.can_proctor() {
        Some(url::temporary_signed_route(
            downloads::event_berita_acara_pdf,
            5.minutes(),
            &exam_event,
        )?)
    } else {
        None
    };

    Ok(inertia::render(
        "Reports/EventLedger",
        props! {
            event => serde_json::json!({
                "id": exam_event.id,
                "name": exam_event.name,
            }),
            columns => columns,
            rows => rows,
            exports => serde_json::json!({
                "ledger_excel_url": ledger_excel_url,
                "berita_acara_pdf_url": berita_acara_pdf_url,
            }),
        },
    ))
}

pub async fn item_analysis(
    Authenticated(user): Authenticated<User>,
    question_bank: QuestionBank,
    Query(filters): Query<ItemAnalysisFilters>,
) -> laravel::Result<Page> {
    if !user.role.can_proctor() {
        laravel::abort_unless(can_grade_bank(&user, &question_bank).await?, 403)?;
    }

    let bank = QuestionBank::query()
        .filter(QuestionBank::id.eq(question_bank.id))
        .with(QuestionBank::subject)
        .first()
        .await?
        .or_abort(404)?;

    let questions = Question::query()
        .filter(Question::question_bank_id.eq(bank.id))
        .filter(Question::deleted_at.is_null())
        .order_by(Question::created_at.asc())
        .order_by(Question::id.asc())
        .get()
        .await?;

    let mut ans_query = StudentAnswer::query()
        .filter(StudentAnswer::question_bank_id.eq(bank.id))
        .filter(StudentAnswer::deleted_at.is_null());
    if let Some(sid) = filters.schedule_id {
        ans_query = ans_query.filter(StudentAnswer::schedule_id.eq(sid));
    }
    let answers = ans_query.get().await?;

    let sched_ids: HashSet<Uuid> = answers.iter().map(|a| a.schedule_id).collect();
    let schedules = if sched_ids.is_empty() {
        Vec::new()
    } else {
        let ids: Vec<Uuid> = sched_ids.into_iter().collect();
        ExamSchedule::query()
            .filter(ExamSchedule::id.is_in(&ids))
            .order_by(ExamSchedule::exam_date.desc())
            .get()
            .await?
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

    let mut by_q: HashMap<Uuid, Vec<&StudentAnswer>> = HashMap::new();
    for ans in &answers {
        by_q.entry(ans.question_id).or_default().push(ans);
    }

    let mut items = Vec::with_capacity(questions.len());
    let mut mudah_count = 0usize;
    let mut sedang_count = 0usize;
    let mut sukar_count = 0usize;

    for (idx, q) in questions.iter().enumerate() {
        let attempts = by_q.get(&q.id).map(Vec::as_slice).unwrap_or(&[]);
        let total = attempts.len();
        let mut answered = 0usize;
        let mut correct = 0usize;
        let mut wrong = 0usize;
        let mut subj_sum = 0.0_f64;
        let mut subj_n = 0usize;

        for ans in attempts {
            if ans.is_answered {
                answered += 1;
                if q.question_type == question_type::ESSAY {
                    if let Some(p) = essay_grades.get(&ans.id) {
                        subj_sum += *p;
                        subj_n += 1;
                    }
                } else if q.question_type == question_type::AGREE_DISAGREE {
                    if let Some(p) = arg_grades.get(&ans.id) {
                        subj_sum += *p;
                        subj_n += 1;
                    }
                } else if ans.is_correct {
                    correct += 1;
                } else {
                    wrong += 1;
                }
            }
        }

        let unanswered = total.saturating_sub(answered);
        let pass_rate = if total > 0 && q.question_type != question_type::ESSAY && q.question_type != question_type::AGREE_DISAGREE {
            ((correct as f64 / total as f64) * 1000.0).round() / 10.0
        } else {
            0.0
        };
        let difficulty = classify_difficulty(q.question_type, pass_rate, total);
        match difficulty.as_str() {
            "Mudah" => mudah_count += 1,
            "Sedang" => sedang_count += 1,
            "Sukar" => sukar_count += 1,
            _ => {}
        }

        let avg_subjective_score = if subj_n > 0 {
            Some(((subj_sum / subj_n as f64) * 100.0).round() / 100.0)
        } else {
            None
        };

        let plain = strip_html_plain(&q.prompt_html);
        let preview: String = if plain.chars().count() > 110 {
            let mut s: String = plain.chars().take(107).collect();
            s.push_str("...");
            s
        } else {
            plain
        };

        items.push(ItemAnalysisRowDto {
            number: idx + 1,
            question_id: q.id,
            question_type: q.question_type,
            question_type_label: question_type::label(q.question_type).to_owned(),
            is_rtl: q.is_rtl,
            prompt_preview: preview,
            prompt_html: q.prompt_html.clone(),
            answered_count: answered,
            correct_count: correct,
            wrong_count: wrong,
            unanswered_count: unanswered,
            total_attempts: total,
            pass_rate,
            difficulty,
            avg_subjective_score,
        });
    }

    Ok(inertia::render(
        "Reports/ItemAnalysis",
        props! {
            bank => serde_json::json!({
                "id": bank.id,
                "code": bank.code,
                "subject_name": bank.subject.name,
            }),
            schedules => schedules.iter().map(|s| serde_json::json!({ "id": s.id, "alias": s.alias })).collect::<Vec<_>>(),
            items => items,
            summary => serde_json::json!({
                "total_questions": questions.len(),
                "mudah": mudah_count,
                "sedang": sedang_count,
                "sukar": sukar_count,
            }),
            filters => serde_json::json!({
                "schedule_id": filters.schedule_id,
            }),
        },
    ))
}
