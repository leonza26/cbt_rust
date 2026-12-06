use std::collections::{HashMap, HashSet};
use std::sync::LazyLock;

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use regex::Regex;
use serde_json::Value;

use crate::models::{
    BankWeights, ExamResult, ExamSchedule, Question, QuestionBank, QuestionOption, StudentAnswer,
    StudentExam, StudentExamStatus, question_type,
};

static RE_HTML_TAGS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"<[^>]+>").expect("valid tag regex"));
static RE_WS: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\s+").expect("valid ws regex"));

#[derive(Debug, db::FromRow)]
struct GradeRow {
    student_answer_id: Uuid,
    point: f64,
}

pub fn strip_html_plain(raw: &str) -> String {
    let without_tags = RE_HTML_TAGS.replace_all(raw, " ");
    let unescaped = without_tags
        .replace("&nbsp;", " ")
        .replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'");
    RE_WS.replace_all(unescaped.trim(), " ").into_owned()
}

/// Mengevaluasi jawaban mentah JSON peserta terhadap soal & opsinya.
/// Mengembalikan `(is_answered, is_correct)`.
pub fn evaluate_single_answer(
    question: &Question,
    options: &[QuestionOption],
    raw_payload: Option<&str>,
) -> (bool, bool) {
    let Some(raw) = raw_payload.map(str::trim).filter(|s| !s.is_empty()) else {
        return (false, false);
    };

    let Ok(payload) = serde_json::from_str::<Value>(raw) else {
        return (false, false);
    };

    match question.question_type {
        question_type::PG | question_type::LISTENING | question_type::TRUE_FALSE => {
            let Some(opt_id) = payload
                .get("option_id")
                .and_then(Value::as_str)
                .and_then(|s| s.parse::<Uuid>().ok())
            else {
                return (false, false);
            };
            let matched = options.iter().find(|o| o.id == opt_id);
            (matched.is_some(), matched.is_some_and(|o| o.is_correct))
        }
        question_type::PG_COMPLEX => {
            let Some(arr) = payload.get("option_ids").and_then(Value::as_array) else {
                return (false, false);
            };
            let valid_ids: HashSet<Uuid> = options.iter().map(|o| o.id).collect();
            let picked: HashSet<Uuid> = arr
                .iter()
                .filter_map(Value::as_str)
                .filter_map(|s| s.parse::<Uuid>().ok())
                .filter(|id| valid_ids.contains(id))
                .collect();

            if picked.is_empty() {
                return (false, false);
            }

            let expected: HashSet<Uuid> = options
                .iter()
                .filter(|o| o.is_correct)
                .map(|o| o.id)
                .collect();
            (true, !expected.is_empty() && picked == expected)
        }
        question_type::MATCHING => {
            let Some(map) = payload.get("pairs").and_then(Value::as_object) else {
                return (false, false);
            };
            let has_any = map
                .values()
                .filter_map(Value::as_str)
                .any(|s| !s.trim().is_empty());
            if !has_any || options.is_empty() {
                return (has_any, false);
            }

            let all_match = options.iter().all(|opt| {
                let key = opt.id.to_string();
                let submitted = map
                    .get(&key)
                    .and_then(Value::as_str)
                    .map(str::trim)
                    .unwrap_or("");
                let expected = opt
                    .meta_json
                    .as_ref()
                    .and_then(|m| m.get("pair"))
                    .and_then(Value::as_str)
                    .map(strip_html_plain)
                    .unwrap_or_default();
                !expected.is_empty() && submitted.eq_ignore_ascii_case(expected.trim())
            });

            (true, all_match)
        }
        question_type::SHORT_ANSWER => {
            let text = payload
                .get("text")
                .and_then(Value::as_str)
                .map(str::trim)
                .unwrap_or("");
            if text.is_empty() {
                return (false, false);
            }

            let is_match = options.iter().any(|opt| {
                let target = strip_html_plain(&opt.option_html);
                if target.is_empty() {
                    return false;
                }
                if question.case_sensitive {
                    text == target
                } else {
                    text.eq_ignore_ascii_case(&target)
                }
            });
            (true, is_match)
        }
        question_type::ORDERING => {
            let Some(arr) = payload.get("order").and_then(Value::as_array) else {
                return (false, false);
            };
            let submitted: Vec<Uuid> = arr
                .iter()
                .filter_map(Value::as_str)
                .filter_map(|s| s.parse::<Uuid>().ok())
                .collect();
            if submitted.len() != options.len() || options.is_empty() {
                return (!submitted.is_empty(), false);
            }

            let mut expected = options.to_vec();
            expected.sort_by_key(|opt| {
                let order = opt
                    .meta_json
                    .as_ref()
                    .and_then(|m| m.get("correct_order"))
                    .and_then(Value::as_i64)
                    .unwrap_or(opt.sort_order as i64);
                (order, opt.sort_order)
            });
            let expected_ids: Vec<Uuid> = expected.into_iter().map(|o| o.id).collect();
            (true, submitted == expected_ids)
        }
        question_type::AGREE_DISAGREE => {
            let opt_id = payload
                .get("option_id")
                .and_then(Value::as_str)
                .and_then(|s| s.parse::<Uuid>().ok());
            let arg = payload
                .get("argument")
                .and_then(Value::as_str)
                .map(str::trim)
                .unwrap_or("");
            let Some(oid) = opt_id else {
                return (!arg.is_empty(), false);
            };
            let matched = options.iter().find(|o| o.id == oid);
            let answered = matched.is_some() && !arg.is_empty();
            (answered, matched.is_some_and(|o| o.is_correct))
        }
        question_type::ESSAY => {
            let text = payload
                .get("text")
                .and_then(Value::as_str)
                .map(str::trim)
                .unwrap_or("");
            (!text.is_empty(), false)
        }
        _ => (false, false),
    }
}

/// Menutup sesi ujian peserta, mengevaluasi seluruh jawaban objektif, dan menyimpan `exam_results`.
pub async fn finalize_and_score_exam(
    student_exam: &mut StudentExam,
    _schedule: &ExamSchedule,
) -> laravel::Result<Vec<ExamResult>> {
    let now = laravel::now().timestamp();
    if student_exam.status != StudentExamStatus::Finished {
        update!(student_exam {
            status: StudentExamStatus::Finished,
            finished_at: Some(now),
            remaining_seconds: 0,
        })
        .await?;
    }

    recalculate_exam_results(student_exam).await
}

/// Menghitung ulang skor seluruh bank soal untuk satu `StudentExam` berdasarkan jawaban & nilai korektor.
pub async fn recalculate_exam_results(student_exam: &StudentExam) -> laravel::Result<Vec<ExamResult>> {
    let answers = StudentAnswer::query()
        .filter(StudentAnswer::student_exam_id.eq(student_exam.id))
        .filter(StudentAnswer::deleted_at.is_null())
        .with(StudentAnswer::question.with(Question::options.query(|opts| {
            opts.filter(QuestionOption::deleted_at.is_null())
                .order_by(QuestionOption::sort_order.asc())
        })))
        .order_by(StudentAnswer::display_order.asc())
        .get()
        .await?;

    let mut bank_ids: Vec<Uuid> = answers.iter().map(|a| a.question_bank_id).collect();
    bank_ids.sort();
    bank_ids.dedup();

    if bank_ids.is_empty() {
        return Ok(Vec::new());
    }

    let banks = QuestionBank::query()
        .filter(QuestionBank::id.is_in(&bank_ids))
        .get()
        .await?;
    let bank_map: HashMap<Uuid, QuestionBank> = banks.into_iter().map(|b| (b.id, b)).collect();

    let stu_id = student_exam.student_id;
    let essay_grades = db::query!(
        "SELECT student_answer_id, point FROM essay_grades WHERE student_id = {stu_id} AND deleted_at IS NULL"
    )
    .select_as::<GradeRow>()
    .await?
    .into_iter()
    .map(|g| (g.student_answer_id, g.point))
    .collect::<HashMap<_, _>>();

    let arg_grades = db::query!(
        "SELECT student_answer_id, point FROM argument_grades WHERE student_id = {stu_id} AND deleted_at IS NULL"
    )
    .select_as::<GradeRow>()
    .await?
    .into_iter()
    .map(|g| (g.student_answer_id, g.point))
    .collect::<HashMap<_, _>>();

    let mut by_bank: HashMap<Uuid, Vec<&StudentAnswer>> = HashMap::new();
    for ans in &answers {
        by_bank.entry(ans.question_bank_id).or_default().push(ans);
    }

    let results = db::transaction(async |_| {
        let mut saved_results = Vec::new();

        for bank_id in &bank_ids {
            let Some(bank_answers) = by_bank.get(bank_id) else {
                continue;
            };
            let weights = bank_map
                .get(bank_id)
                .map(|b| BankWeights::from_value(&b.weights_json))
                .unwrap_or_default();

            let mut stats = CategoryTally::default();
            let mut essay_pts = 0.0_f64;
            let mut arg_pts = 0.0_f64;

            for ans in bank_answers {
                let q = &*ans.question;
                let (is_answered, is_correct) =
                    evaluate_single_answer(q, &q.options, ans.answer_payload.as_deref());

                if ans.is_answered != is_answered || ans.is_correct != is_correct {
                    let ans_id = ans.id;
                    update!(StudentAnswer::query().filter(StudentAnswer::id.eq(ans_id)) {
                        is_answered,
                        is_correct,
                    })
                    .await?;
                }

                if !is_answered {
                    stats.unanswered += 1;
                }

                match q.question_type {
                    question_type::PG => {
                        stats.pg_total += 1;
                        if is_correct {
                            stats.pg_correct += 1;
                        } else if is_answered {
                            stats.pg_wrong += 1;
                        }
                    }
                    question_type::PG_COMPLEX => {
                        stats.pg_complex_total += 1;
                        if is_correct {
                            stats.pg_complex_correct += 1;
                        } else if is_answered {
                            stats.pg_complex_wrong += 1;
                        }
                    }
                    question_type::LISTENING => {
                        stats.listening_total += 1;
                        if is_correct {
                            stats.listening_correct += 1;
                        } else if is_answered {
                            stats.listening_wrong += 1;
                        }
                    }
                    question_type::SHORT_ANSWER => {
                        stats.short_total += 1;
                        if is_correct {
                            stats.short_correct += 1;
                        } else if is_answered {
                            stats.short_wrong += 1;
                        }
                    }
                    question_type::MATCHING => {
                        stats.matching_total += 1;
                        if is_correct {
                            stats.matching_correct += 1;
                        } else if is_answered {
                            stats.matching_wrong += 1;
                        }
                    }
                    question_type::ORDERING => {
                        stats.ordering_total += 1;
                        if is_correct {
                            stats.ordering_correct += 1;
                        } else if is_answered {
                            stats.ordering_wrong += 1;
                        }
                    }
                    question_type::TRUE_FALSE => {
                        stats.tf_total += 1;
                        if is_correct {
                            stats.tf_correct += 1;
                        } else if is_answered {
                            stats.tf_wrong += 1;
                        }
                    }
                    question_type::ESSAY => {
                        stats.essay_total += 1;
                        if let Some(p) = essay_grades.get(&ans.id) {
                            essay_pts += *p;
                        }
                    }
                    question_type::AGREE_DISAGREE => {
                        stats.arg_total += 1;
                        if let Some(p) = arg_grades.get(&ans.id) {
                            arg_pts += *p;
                        }
                    }
                    _ => {}
                }
            }

            let total_score = compute_weighted_score(&weights, &stats, essay_pts, arg_pts);
            let essay_score = (essay_pts * 100.0).round() / 100.0;
            let argument_score = (arg_pts * 100.0).round() / 100.0;

            let existing = ExamResult::query()
                .filter(ExamResult::student_id.eq(student_exam.student_id))
                .filter(ExamResult::schedule_id.eq(student_exam.schedule_id))
                .filter(ExamResult::question_bank_id.eq(*bank_id))
                .first()
                .await?;

            let saved = if let Some(mut row) = existing {
                update!(row {
                    student_exam_id: student_exam.id,
                    pg_correct: stats.pg_correct,
                    pg_wrong: stats.pg_wrong,
                    pg_complex_correct: stats.pg_complex_correct,
                    pg_complex_wrong: stats.pg_complex_wrong,
                    listening_correct: stats.listening_correct,
                    listening_wrong: stats.listening_wrong,
                    short_answer_correct: stats.short_correct,
                    short_answer_wrong: stats.short_wrong,
                    matching_correct: stats.matching_correct,
                    matching_wrong: stats.matching_wrong,
                    ordering_correct: stats.ordering_correct,
                    ordering_wrong: stats.ordering_wrong,
                    true_false_correct: stats.tf_correct,
                    true_false_wrong: stats.tf_wrong,
                    essay_score,
                    argument_score,
                    unanswered_count: stats.unanswered,
                    total_score,
                    deleted_at: None::<laravel::time::Timestamp>,
                    deleted_by: None::<Uuid>,
                })
                .await?;
                row
            } else {
                create!(ExamResult {
                    student_exam_id: student_exam.id,
                    question_bank_id: *bank_id,
                    student_id: student_exam.student_id,
                    schedule_id: student_exam.schedule_id,
                    pg_correct: stats.pg_correct,
                    pg_wrong: stats.pg_wrong,
                    pg_complex_correct: stats.pg_complex_correct,
                    pg_complex_wrong: stats.pg_complex_wrong,
                    listening_correct: stats.listening_correct,
                    listening_wrong: stats.listening_wrong,
                    short_answer_correct: stats.short_correct,
                    short_answer_wrong: stats.short_wrong,
                    matching_correct: stats.matching_correct,
                    matching_wrong: stats.matching_wrong,
                    ordering_correct: stats.ordering_correct,
                    ordering_wrong: stats.ordering_wrong,
                    true_false_correct: stats.tf_correct,
                    true_false_wrong: stats.tf_wrong,
                    essay_score,
                    argument_score,
                    unanswered_count: stats.unanswered,
                    total_score,
                })
                .await?
            };

            saved_results.push(saved);
        }

        Ok::<_, laravel::Error>(saved_results)
    })
    .await?;

    Ok(results)
}

#[derive(Default)]
struct CategoryTally {
    pg_correct: i32,
    pg_wrong: i32,
    pg_total: i32,
    pg_complex_correct: i32,
    pg_complex_wrong: i32,
    pg_complex_total: i32,
    listening_correct: i32,
    listening_wrong: i32,
    listening_total: i32,
    short_correct: i32,
    short_wrong: i32,
    short_total: i32,
    matching_correct: i32,
    matching_wrong: i32,
    matching_total: i32,
    ordering_correct: i32,
    ordering_wrong: i32,
    ordering_total: i32,
    tf_correct: i32,
    tf_wrong: i32,
    tf_total: i32,
    essay_total: i32,
    arg_total: i32,
    unanswered: i32,
}

fn compute_weighted_score(
    weights: &BankWeights,
    s: &CategoryTally,
    essay_pts: f64,
    arg_pts: f64,
) -> f64 {
    let contrib = |weight: i32, correct: i32, total: i32| -> f64 {
        if weight > 0 && total > 0 {
            (weight as f64) * (correct as f64 / total as f64)
        } else {
            0.0
        }
    };

    let present_weight = [
        (s.pg_total, weights.pilihan_ganda),
        (s.pg_complex_total, weights.pilihan_ganda_komplek),
        (s.listening_total, weights.listening),
        (s.short_total, weights.isian_singkat),
        (s.matching_total, weights.menjodohkan),
        (s.ordering_total, weights.mengurutkan),
        (s.tf_total, weights.benar_salah),
        (s.essay_total, weights.esay),
        (s.arg_total, weights.setuju_tidak),
    ]
    .into_iter()
    .filter(|(t, _)| *t > 0)
    .map(|(_, w)| w)
    .sum::<i32>();

    let raw = if present_weight > 0 {
        contrib(weights.pilihan_ganda, s.pg_correct, s.pg_total)
            + contrib(weights.pilihan_ganda_komplek, s.pg_complex_correct, s.pg_complex_total)
            + contrib(weights.listening, s.listening_correct, s.listening_total)
            + contrib(weights.isian_singkat, s.short_correct, s.short_total)
            + contrib(weights.menjodohkan, s.matching_correct, s.matching_total)
            + contrib(weights.mengurutkan, s.ordering_correct, s.ordering_total)
            + contrib(weights.benar_salah, s.tf_correct, s.tf_total)
            + essay_pts
            + arg_pts
    } else {
        let total_obj = s.pg_total
            + s.pg_complex_total
            + s.listening_total
            + s.short_total
            + s.matching_total
            + s.ordering_total
            + s.tf_total;
        let total_ok = s.pg_correct
            + s.pg_complex_correct
            + s.listening_correct
            + s.short_correct
            + s.matching_correct
            + s.ordering_correct
            + s.tf_correct;
        if total_obj > 0 {
            100.0 * (total_ok as f64 / total_obj as f64)
        } else {
            essay_pts + arg_pts
        }
    };

    (raw.clamp(0.0, 100.0) * 100.0).round() / 100.0
}
