use std::collections::HashMap;

use laravel::db;
use laravel::inertia::{self, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::str::Uuid;
use laravel::validation::{ValidRequest, invalid};
use serde::Serialize;
use serde_json::{Value, json};

use crate::http::guards::STUDENT_COOKIE;
use crate::models::{
    AuditLog, ExamResult, ExamSchedule, ExamScheduleStatus, ExamToken, Question, QuestionOption,
    Setting, Student, StudentAnswer, StudentExam, StudentExamStatus, StudentStatus, question_type,
};
use crate::services::exam_engine::{
    check_seb_access, eligible_schedules_for_student, initialize_or_resume_exam, shuffle_slice,
};
use crate::services::proctor_hub::{ProctorEvent, proctor_hub};
use crate::services::scoring::{evaluate_single_answer, finalize_and_score_exam, strip_html_plain};

#[laravel::input]
#[validate(anyone)]
pub struct StartExamInput {
    pub token: Option<String>,
}

#[laravel::input]
pub struct AnswerPatchItemInput {
    #[validate(required)]
    pub student_answer_id: Uuid,
    pub answer_payload: Option<String>,
    #[serde(default)]
    pub is_doubtful: bool,
}

#[laravel::input]
#[validate(anyone)]
pub struct SaveAnswersInput {
    #[validate(required, min_items(1), max_items(200))]
    pub items: Vec<AnswerPatchItemInput>,
}

#[laravel::input]
#[validate(anyone)]
pub struct RecordAudioPlayInput {
    #[validate(required)]
    pub student_answer_id: Uuid,
}

#[laravel::input]
#[validate(anyone)]
pub struct ScheduleActionInput {
    #[validate(required)]
    pub schedule_id: Uuid,
    pub reason: Option<String>,
}

#[derive(Serialize)]
struct StudentOptionDto {
    id: Uuid,
    option_html: String,
    require_argument: bool,
}

#[derive(Serialize)]
struct StudentQuestionItemDto {
    student_answer_id: Uuid,
    display_order: i32,
    question_id: Uuid,
    question_type: i8,
    layout: i8,
    is_rtl: bool,
    prompt_html: String,
    reference_html: Option<String>,
    audio_path: Option<String>,
    max_audio_plays: i8,
    audio_play_count: i32,
    direction: String,
    options: Vec<StudentOptionDto>,
    pair_choices: Vec<String>,
    answer_payload: Option<String>,
    is_doubtful: bool,
}

pub async fn start(
    Authenticated(student): Authenticated<Student>,
    exam_schedule: ExamSchedule,
    input: ValidRequest<StartExamInput>,
) -> laravel::Result<Response> {
    if exam_schedule.deleted_at.is_some() || exam_schedule.status != ExamScheduleStatus::Active {
        laravel::abort!(403, "Jadwal ujian belum diaktifkan atau sudah berakhir.");
    }

    let limit = Limit::per_minute(15);
    let rate_key = format!("exam-start:{}", student.id);
    rate_limit::check(&rate_key, limit).await??;

    let req = input.request();
    if !check_seb_access(&exam_schedule, req) {
        return Ok((
            StatusCode::FORBIDDEN,
            Json(json!({
                "message": "Jadwal ini mewajibkan Safe Exam Browser / ExamBrowser terkonfigurasi.",
            })),
        )
            .into_response());
    }

    let eligible = eligible_schedules_for_student(&student, req).await?;
    let Some(summary) = eligible.into_iter().find(|s| s.id == exam_schedule.id) else {
        laravel::abort!(403, "Anda tidak terdaftar pada sesi atau kelompok jadwal ini.");
    };

    let existing_se = StudentExam::query()
        .filter(StudentExam::student_id.eq(student.id))
        .filter(StudentExam::schedule_id.eq(exam_schedule.id))
        .filter(StudentExam::deleted_at.is_null())
        .first()
        .await?;

    if let Some(ref se) = existing_se
        && se.status == StudentExamStatus::Finished
    {
        return Ok(Json(json!({
            "student_exam_id": se.id,
            "redirect_url": format!("/exam/schedules/{}/result", exam_schedule.id),
        }))
        .into_response());
    }

    if exam_schedule.require_token && existing_se.is_none() {
        let entered = input
            .token
            .as_deref()
            .map(str::trim)
            .unwrap_or("")
            .to_ascii_uppercase();
        let active_token = ExamToken::active_valid().await?;
        let valid_match = active_token
            .as_ref()
            .is_some_and(|t| t.token.eq_ignore_ascii_case(&entered));
        if entered.is_empty() || !valid_match {
            rate_limit::hit(&rate_key, limit).await?;
            invalid!(token => "Token ujian tidak sesuai atau masa berlaku token telah habis.");
        }
        rate_limit::clear(&rate_key).await?;
    }

    let ip = Some(req.ip().to_string());
    let browser = req
        .header("user-agent")
        .map(|ua| ua.chars().take(100).collect::<String>());

    let se = initialize_or_resume_exam(
        &student,
        &exam_schedule,
        &summary.bank_ids,
        ip,
        browser,
    )
    .await?;

    proctor_hub().publish(ProctorEvent {
        kind: "started".to_owned(),
        schedule_id: exam_schedule.id,
        student_id: Some(student.id),
        student_name: Some(student.name),
        exam_number: Some(student.exam_number),
        message: "Peserta mulai mengerjakan ujian.".to_owned(),
        severity: "info".to_owned(),
        timestamp: ProctorEvent::now_label(),
    });

    Ok(Json(json!({
        "student_exam_id": se.id,
        "redirect_url": format!("/exam/schedules/{}/take", exam_schedule.id),
    }))
    .into_response())
}

pub async fn take(
    Authenticated(student): Authenticated<Student>,
    exam_schedule: ExamSchedule,
    request: Request,
) -> laravel::Result<Response> {
    if exam_schedule.deleted_at.is_some() {
        laravel::abort!(404);
    }

    if !check_seb_access(&exam_schedule, &request) {
        return Ok(Redirect::to("/exam")
            .with("error", "Jadwal ini hanya dapat dibuka melalui ExamBrowser.")
            .into_response());
    }

    let Some(mut se) = StudentExam::query()
        .filter(StudentExam::student_id.eq(student.id))
        .filter(StudentExam::schedule_id.eq(exam_schedule.id))
        .filter(StudentExam::deleted_at.is_null())
        .first()
        .await?
    else {
        return Ok(Redirect::to("/exam")
            .with("error", "Silakan klik Mulai Ujian terlebih dahulu.")
            .into_response());
    };

    if se.status == StudentExamStatus::Finished {
        return Ok(
            Redirect::to(format!("/exam/schedules/{}/result", exam_schedule.id)).into_response(),
        );
    }

    let now = laravel::now().timestamp();
    let remaining_seconds = se.compute_remaining_seconds(&exam_schedule, now);
    if remaining_seconds <= 0 {
        finalize_and_score_exam(&mut se, &exam_schedule).await?;
        return Ok(
            Redirect::to(format!("/exam/schedules/{}/result", exam_schedule.id)).into_response(),
        );
    }

    let answers = StudentAnswer::query()
        .filter(StudentAnswer::student_exam_id.eq(se.id))
        .filter(StudentAnswer::deleted_at.is_null())
        .with(StudentAnswer::question.with(Question::options.query(|opts| {
            opts.filter(QuestionOption::deleted_at.is_null())
                .order_by(QuestionOption::sort_order.asc())
        })))
        .order_by(StudentAnswer::display_order.asc())
        .get()
        .await?;

    let items: Vec<StudentQuestionItemDto> = answers
        .into_iter()
        .map(build_safe_student_item)
        .collect();

    let elapsed_minutes = se.elapsed_minutes(now);

    Ok(inertia::render(
        "Exam/Take",
        props! {
            student => serde_json::json!({
                "id": student.id,
                "exam_number": student.exam_number,
                "name": student.name,
                "session_number": student.session_number,
                "antiblock": student.antiblock,
            }),
            examMeta => serde_json::json!({
                "schedule_id": exam_schedule.id,
                "schedule_alias": exam_schedule.alias,
                "student_exam_id": se.id,
                "duration_seconds": exam_schedule.duration_seconds,
                "extra_minutes": se.extra_minutes,
                "remaining_seconds": remaining_seconds,
                "min_test_minutes": exam_schedule.min_test_minutes,
                "elapsed_minutes": elapsed_minutes,
                "max_tab_leaves": exam_schedule.max_tab_leaves,
                "tab_leave_count": se.tab_leave_count,
            }),
            questions => items,
        },
    )
    .into_response())
}

pub async fn save_answers(
    Authenticated(student): Authenticated<Student>,
    Valid(form): Valid<SaveAnswersInput>,
) -> laravel::Result<Json<Value>> {
    let ids: Vec<Uuid> = form.items.iter().map(|i| i.student_answer_id).collect();
    let existing = StudentAnswer::query()
        .filter(StudentAnswer::id.is_in(&ids))
        .filter(StudentAnswer::student_id.eq(student.id))
        .filter(StudentAnswer::deleted_at.is_null())
        .with(StudentAnswer::question.with(Question::options.query(|opts| {
            opts.filter(QuestionOption::deleted_at.is_null())
                .order_by(QuestionOption::sort_order.asc())
        })))
        .get()
        .await?;

    let answer_map: HashMap<Uuid, StudentAnswer> = existing
        .into_iter()
        .map(|a| (a.id, a))
        .collect();

    let Some(first_ans) = answer_map.values().next() else {
        laravel::abort!(404, "Lembar jawaban tidak ditemukan.");
    };

    let se = StudentExam::find_or_fail(first_ans.student_exam_id).await?;
    if se.student_id != student.id || se.status == StudentExamStatus::Finished {
        laravel::abort!(403, "Sesi ujian sudah ditutup.");
    }

    let schedule_id = se.schedule_id;
    let schedule = ExamSchedule::find_or_fail(schedule_id).await?;
    let now = laravel::now().timestamp();
    if se.compute_remaining_seconds(&schedule, now) <= 0 {
        laravel::abort!(403, "Waktu pengerjaan ujian telah habis.");
    }

    let updates: Vec<(Uuid, Option<String>, bool, bool, bool)> = form
        .items
        .into_iter()
        .filter_map(|item| {
            let ans = answer_map.get(&item.student_answer_id)?;
            if ans.student_exam_id != se.id {
                return None;
            }
            let q = &*ans.question;
            let (is_answered, is_correct) =
                evaluate_single_answer(q, &q.options, item.answer_payload.as_deref());
            Some((
                ans.id,
                item.answer_payload,
                item.is_doubtful,
                is_answered,
                is_correct,
            ))
        })
        .collect();

    let saved_count = updates.len();
    db::transaction(async |_| {
        for (aid, payload, is_doubtful, is_answered, is_correct) in &updates {
            update!(StudentAnswer::query().filter(StudentAnswer::id.eq(*aid)) {
                answer_payload: payload.clone(),
                is_doubtful: *is_doubtful,
                is_answered: *is_answered,
                is_correct: *is_correct,
            })
            .await?;
        }
        Ok::<_, laravel::Error>(())
    })
    .await?;

    proctor_hub().publish(ProctorEvent {
        kind: "progress".to_owned(),
        schedule_id,
        student_id: Some(student.id),
        student_name: Some(student.name),
        exam_number: Some(student.exam_number),
        message: format!("{saved_count} jawaban tersimpan."),
        severity: "info".to_owned(),
        timestamp: ProctorEvent::now_label(),
    });

    Ok(Json(json!({
        "saved": saved_count,
        "server_time": laravel::now().to_string(),
    })))
}

pub async fn record_audio_play(
    Authenticated(student): Authenticated<Student>,
    Valid(form): Valid<RecordAudioPlayInput>,
) -> laravel::Result<Json<Value>> {
    let mut ans = StudentAnswer::query()
        .filter(StudentAnswer::id.eq(form.student_answer_id))
        .filter(StudentAnswer::student_id.eq(student.id))
        .filter(StudentAnswer::deleted_at.is_null())
        .with(StudentAnswer::question)
        .first()
        .await?
        .or_abort(404)?;

    let se = StudentExam::find_or_fail(ans.student_exam_id).await?;
    if se.status == StudentExamStatus::Finished {
        laravel::abort!(403, "Ujian sudah selesai.");
    }

    let max_plays = ans.question.max_audio_plays;
    if max_plays > 0 && ans.audio_play_count >= max_plays as i32 {
        invalid!(student_answer_id => "Kesempatan memutar audio untuk soal ini sudah habis.");
    }

    let next_count = ans.audio_play_count + 1;
    update!(ans {
        audio_play_count: next_count,
    })
    .await?;

    Ok(Json(json!({
        "audio_play_count": next_count,
        "max_audio_plays": max_plays,
    })))
}

pub async fn heartbeat(
    Authenticated(student): Authenticated<Student>,
    Valid(form): Valid<ScheduleActionInput>,
) -> laravel::Result<Json<Value>> {
    let schedule = ExamSchedule::find_or_fail(form.schedule_id).await?;
    let mut se = StudentExam::query()
        .filter(StudentExam::student_id.eq(student.id))
        .filter(StudentExam::schedule_id.eq(schedule.id))
        .filter(StudentExam::deleted_at.is_null())
        .first()
        .await?
        .or_abort(404)?;

    if se.status == StudentExamStatus::Finished {
        return Ok(Json(json!({
            "status": "finished",
            "remaining_seconds": 0,
            "extra_minutes": se.extra_minutes,
        })));
    }

    let now = laravel::now().timestamp();
    let remaining = se.compute_remaining_seconds(&schedule, now);

    if remaining <= 0 {
        finalize_and_score_exam(&mut se, &schedule).await?;
        proctor_hub().publish(ProctorEvent {
            kind: "finished".to_owned(),
            schedule_id: schedule.id,
            student_id: Some(student.id),
            student_name: Some(student.name),
            exam_number: Some(student.exam_number),
            message: "Waktu ujian habis — sistem menutup ujian otomatis.".to_owned(),
            severity: "info".to_owned(),
            timestamp: ProctorEvent::now_label(),
        });

        return Ok(Json(json!({
            "status": "finished",
            "remaining_seconds": 0,
            "extra_minutes": se.extra_minutes,
        })));
    }

    update!(se {
        last_heartbeat_at: Some(now),
        remaining_seconds: remaining,
    })
    .await?;

    proctor_hub().publish(ProctorEvent {
        kind: "heartbeat".to_owned(),
        schedule_id: schedule.id,
        student_id: Some(student.id),
        student_name: Some(student.name),
        exam_number: Some(student.exam_number),
        message: "Heartbeat aktif.".to_owned(),
        severity: "info".to_owned(),
        timestamp: ProctorEvent::now_label(),
    });

    Ok(Json(json!({
        "status": se.status.as_str(),
        "remaining_seconds": remaining,
        "extra_minutes": se.extra_minutes,
        "tab_leave_count": se.tab_leave_count,
        "max_tab_leaves": schedule.max_tab_leaves,
        "elapsed_minutes": se.elapsed_minutes(now),
    })))
}

pub async fn leave_counter(
    Authenticated(mut student): Authenticated<Student>,
    Valid(form): Valid<ScheduleActionInput>,
) -> laravel::Result<Response> {
    let schedule = ExamSchedule::find_or_fail(form.schedule_id).await?;
    let mut se = StudentExam::query()
        .filter(StudentExam::student_id.eq(student.id))
        .filter(StudentExam::schedule_id.eq(schedule.id))
        .filter(StudentExam::deleted_at.is_null())
        .first()
        .await?
        .or_abort(404)?;

    if se.status == StudentExamStatus::Finished {
        return Ok(Json(json!({
            "tab_leave_count": se.tab_leave_count,
            "blocked": false,
        }))
        .into_response());
    }

    let next_count = se.tab_leave_count + 1;
    update!(se {
        tab_leave_count: next_count,
    })
    .await?;

    let max_leaves = schedule.max_tab_leaves.max(1) as i32;
    let should_block = !student.antiblock && next_count >= max_leaves;

    if should_block {
        let reason = format!("Melebihi batas pindah tab ({next_count}/{max_leaves}).");
        let stu_id = student.id;
        let stu_name = student.name.clone();
        let exam_no = student.exam_number.clone();

        update!(student {
            status: StudentStatus::Suspended,
            block_reason: Some(reason.clone()),
            session_token_hash: None::<String>,
        })
        .await?;

        proctor_hub().publish(ProctorEvent {
            kind: "blocked".to_owned(),
            schedule_id: schedule.id,
            student_id: Some(stu_id),
            student_name: Some(stu_name),
            exam_number: Some(exam_no),
            message: format!("Terblokir otomatis — {reason}"),
            severity: "danger".to_owned(),
            timestamp: ProctorEvent::now_label(),
        });

        AuditLog::record(
            None,
            "system",
            "student.auto_block",
            "students",
            Some(stu_id.to_string()),
            Some(json!({ "schedule_id": schedule.id, "tab_leave_count": next_count })),
            None,
        )
        .await?;

        return Ok(Json(json!({
            "tab_leave_count": next_count,
            "max_tab_leaves": max_leaves,
            "blocked": true,
            "reason": reason,
        }))
        .without_cookie(STUDENT_COOKIE)
        .into_response());
    }

    proctor_hub().publish(ProctorEvent {
        kind: "tab_leave".to_owned(),
        schedule_id: schedule.id,
        student_id: Some(student.id),
        student_name: Some(student.name),
        exam_number: Some(student.exam_number),
        message: format!(
            "Peringatan pindah tab ({next_count}/{max_leaves}){}",
            if student.antiblock { " [Antiblock]" } else { "" }
        ),
        severity: "warning".to_owned(),
        timestamp: ProctorEvent::now_label(),
    });

    Ok(Json(json!({
        "tab_leave_count": next_count,
        "max_tab_leaves": max_leaves,
        "blocked": false,
    }))
    .into_response())
}

pub async fn finish(
    Authenticated(student): Authenticated<Student>,
    Valid(form): Valid<ScheduleActionInput>,
) -> laravel::Result<Json<Value>> {
    let schedule = ExamSchedule::find_or_fail(form.schedule_id).await?;
    let mut se = StudentExam::query()
        .filter(StudentExam::student_id.eq(student.id))
        .filter(StudentExam::schedule_id.eq(schedule.id))
        .filter(StudentExam::deleted_at.is_null())
        .first()
        .await?
        .or_abort(404)?;

    if se.status == StudentExamStatus::Finished {
        return Ok(Json(json!({
            "status": "finished",
            "redirect_url": format!("/exam/schedules/{}/result", schedule.id),
        })));
    }

    let now = laravel::now().timestamp();
    let remaining = se.compute_remaining_seconds(&schedule, now);
    let elapsed_minutes = se.elapsed_minutes(now);

    if remaining > 0
        && schedule.min_test_minutes > 0
        && elapsed_minutes < schedule.min_test_minutes
    {
        invalid!(schedule_id => format!(
            "Ujian belum dapat diselesaikan sebelum berjalan minimal {} menit (baru {} menit).",
            schedule.min_test_minutes, elapsed_minutes
        ));
    }

    finalize_and_score_exam(&mut se, &schedule).await?;

    proctor_hub().publish(ProctorEvent {
        kind: "finished".to_owned(),
        schedule_id: schedule.id,
        student_id: Some(student.id),
        student_name: Some(student.name),
        exam_number: Some(student.exam_number),
        message: "Peserta telah menyelesaikan ujian.".to_owned(),
        severity: "success".to_owned(),
        timestamp: ProctorEvent::now_label(),
    });

    Ok(Json(json!({
        "status": "finished",
        "redirect_url": format!("/exam/schedules/{}/result", schedule.id),
    })))
}

pub async fn result(
    Authenticated(student): Authenticated<Student>,
    exam_schedule: ExamSchedule,
) -> laravel::Result<inertia::Page> {
    if exam_schedule.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let settings = Setting::exam_global().await?;

    let results = if exam_schedule.view_result {
        ExamResult::query()
            .filter(ExamResult::student_id.eq(student.id))
            .filter(ExamResult::schedule_id.eq(exam_schedule.id))
            .filter(ExamResult::deleted_at.is_null())
            .with(ExamResult::question_bank)
            .get()
            .await?
            .into_iter()
            .map(|r| {
                serde_json::json!({
                    "id": r.id,
                    "bank_code": r.question_bank.code,
                    "total_score": r.total_score,
                    "pg_correct": r.pg_correct,
                    "pg_wrong": r.pg_wrong,
                    "unanswered_count": r.unanswered_count,
                })
            })
            .collect::<Vec<_>>()
    } else {
        Vec::new()
    };

    Ok(inertia::render(
        "Exam/Result",
        props! {
            schedule => serde_json::json!({
                "id": exam_schedule.id,
                "alias": exam_schedule.alias,
                "view_result": exam_schedule.view_result,
            }),
            student => serde_json::json!({
                "name": student.name,
                "exam_number": student.exam_number,
            }),
            finishMessage => settings.finish_message,
            results => results,
        },
    ))
}

/// Membangun DTO soal aman untuk peserta tanpa kunci jawaban (`is_correct`, `pair`, `correct_order`, atau rubrik esai).
fn build_safe_student_item(ans: StudentAnswer) -> StudentQuestionItemDto {
    let q = &*ans.question;

    let mut opts: Vec<&QuestionOption> = q.options.iter().collect();
    if let Some(order_arr) = ans
        .option_order_json
        .as_ref()
        .and_then(Value::as_array)
    {
        let order_idx: HashMap<Uuid, usize> = order_arr
            .iter()
            .filter_map(Value::as_str)
            .filter_map(|s| s.parse::<Uuid>().ok())
            .enumerate()
            .map(|(i, id)| (id, i))
            .collect();
        opts.sort_by_key(|o| order_idx.get(&o.id).copied().unwrap_or(usize::MAX));
    }

    let mut pair_choices: Vec<String> = Vec::new();
    if q.question_type == question_type::MATCHING {
        for opt in &opts {
            if let Some(pair) = opt
                .meta_json
                .as_ref()
                .and_then(|m| m.get("pair"))
                .and_then(Value::as_str)
            {
                let plain = strip_html_plain(pair);
                if !plain.is_empty() && !pair_choices.contains(&plain) {
                    pair_choices.push(plain);
                }
            }
        }
        shuffle_slice(&mut pair_choices);
    }

    let safe_options = opts
        .into_iter()
        .map(|o| StudentOptionDto {
            id: o.id,
            option_html: o.option_html.clone(),
            require_argument: o
                .meta_json
                .as_ref()
                .and_then(|m| m.get("require_argument"))
                .and_then(Value::as_bool)
                .unwrap_or(q.question_type == question_type::AGREE_DISAGREE),
        })
        .collect();

    let safe_reference = if matches!(q.question_type, question_type::ESSAY | question_type::SHORT_ANSWER) {
        None
    } else {
        q.reference_html.clone()
    };

    StudentQuestionItemDto {
        student_answer_id: ans.id,
        display_order: ans.display_order,
        question_id: q.id,
        question_type: q.question_type,
        layout: q.layout,
        is_rtl: q.is_rtl,
        prompt_html: q.prompt_html.clone(),
        reference_html: safe_reference,
        audio_path: q.audio_path.clone(),
        max_audio_plays: q.max_audio_plays,
        audio_play_count: ans.audio_play_count,
        direction: q
            .direction
            .clone()
            .unwrap_or_else(|| if q.is_rtl { "rtl".to_owned() } else { "ltr".to_owned() }),
        options: safe_options,
        pair_choices,
        answer_payload: ans.answer_payload,
        is_doubtful: ans.is_doubtful,
    }
}
