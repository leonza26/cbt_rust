use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use serde::Serialize;

use crate::models::{
    ExamSchedule, ExamScheduleStatus, GroupMember, Question, QuestionBank, QuestionOption,
    Student, StudentAnswer, StudentExam, StudentExamStatus, Subject, question_type,
};

#[derive(Debug, db::FromRow)]
pub struct SessionStudentRow {
    pub student_id: Uuid,
    pub session_number: i8,
}

#[derive(Clone, Debug, Serialize)]
pub struct EligibleScheduleSummary {
    pub id: Uuid,
    pub alias: String,
    pub event_name: Option<String>,
    pub subject_names: Vec<String>,
    pub exam_date: String,
    pub start_time: String,
    pub duration_minutes: i32,
    pub require_token: bool,
    pub seb_required: bool,
    pub view_result: bool,
    pub active_session: i8,
    pub exam_status: String,
    pub remaining_seconds: i32,
    pub student_exam_id: Option<Uuid>,
    pub bank_ids: Vec<Uuid>,
    pub blocked_by_seb: bool,
}

pub fn check_seb_access(schedule: &ExamSchedule, request: &Request) -> bool {
    if !schedule.seb_required {
        return true;
    }

    let ua = request
        .header("user-agent")
        .unwrap_or("")
        .to_ascii_lowercase();
    let has_seb_ua = ua.contains("seb") || ua.contains("exambrowser");

    let key_header = request
        .header("x-safeexambrowser-configkeyhash")
        .or_else(|| request.header("x-exambrowser-key"))
        .unwrap_or("")
        .trim();

    if let Some(expected) = schedule
        .seb_browser_key
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        return key_header.eq_ignore_ascii_case(expected)
            || ua.contains(&expected.to_ascii_lowercase());
    }

    has_seb_ua || !key_header.is_empty()
}

pub async fn eligible_schedules_for_student(
    student: &Student,
    request: &Request,
) -> laravel::Result<Vec<EligibleScheduleSummary>> {
    let schedules = ExamSchedule::query()
        .filter(ExamSchedule::deleted_at.is_null())
        .with((
            ExamSchedule::event,
            ExamSchedule::question_banks.query(|qb| {
                qb.filter(QuestionBank::deleted_at.is_null())
                    .with(QuestionBank::subject.with(Subject::departments))
            }),
            ExamSchedule::groups,
        ))
        .order_by(ExamSchedule::exam_date.desc())
        .order_by(ExamSchedule::start_time.asc())
        .get()
        .await?;

    let student_groups: HashSet<Uuid> = GroupMember::query()
        .filter(GroupMember::student_id.eq(student.id))
        .filter(GroupMember::deleted_at.is_null())
        .get()
        .await?
        .into_iter()
        .map(|m| m.group_id)
        .collect();

    let existing_exams: HashMap<Uuid, StudentExam> = StudentExam::query()
        .filter(StudentExam::student_id.eq(student.id))
        .filter(StudentExam::deleted_at.is_null())
        .get()
        .await?
        .into_iter()
        .map(|se| (se.schedule_id, se))
        .collect();

    let now = laravel::now().timestamp();
    let mut output = Vec::new();

    for schedule in &schedules {
        let existing = existing_exams.get(&schedule.id);
        let is_active = schedule.status == ExamScheduleStatus::Active;

        if !is_active {
            let show_finished = schedule.status == ExamScheduleStatus::Finished
                && schedule.view_result
                && existing.is_some_and(|e| e.status == StudentExamStatus::Finished);
            if !show_finished && existing.is_none_or(|e| e.status == StudentExamStatus::Finished) {
                continue;
            }
        }

        // Check group filter when schedule targets specific groups
        if !schedule.groups.is_empty()
            && existing.is_none()
            && !schedule
                .groups
                .iter()
                .any(|g| g.deleted_at.is_none() && student_groups.contains(&g.id))
        {
            continue;
        }

        // Check session assignment (`schedule_session_students` overrides `student.session_number`)
        if is_active && existing.is_none() {
            let sched_id = schedule.id;
            let assigned = db::query!(
                "SELECT student_id, session_number FROM schedule_session_students WHERE schedule_id = {sched_id}"
            )
            .select_as::<SessionStudentRow>()
            .await?;

            if assigned.is_empty() {
                if student.session_number != schedule.active_session as i32 {
                    continue;
                }
            } else if !assigned
                .iter()
                .any(|row| row.student_id == student.id && row.session_number == schedule.active_session)
            {
                continue;
            }
        }

        // Filter QuestionBanks matching student's religion & department
        let mut eligible_banks = Vec::new();
        let mut subject_names = Vec::new();
        for bank in &schedule.question_banks {
            if bank.deleted_at.is_some() {
                continue;
            }
            let subj = &*bank.subject;
            if subj.deleted_at.is_some() {
                continue;
            }
            if let Some(req_religion) = subj.religion_id
                && req_religion != student.religion_id
            {
                continue;
            }
            if !subj.all_departments
                && !subj.departments.iter().any(|d| d.id == student.department_id)
            {
                continue;
            }
            eligible_banks.push(bank.id);
            if !subject_names.contains(&subj.name) {
                subject_names.push(subj.name.clone());
            }
        }

        if eligible_banks.is_empty() {
            continue;
        }

        let (exam_status, remaining_seconds, student_exam_id) = if let Some(se) = existing {
            (
                se.status.as_str().to_owned(),
                se.compute_remaining_seconds(schedule, now),
                Some(se.id),
            )
        } else {
            (
                "not_started".to_owned(),
                schedule.duration_seconds,
                None,
            )
        };

        let blocked_by_seb = !check_seb_access(schedule, request);

        output.push(EligibleScheduleSummary {
            id: schedule.id,
            alias: schedule.alias.clone(),
            event_name: schedule.event.as_ref().map(|e| e.name.clone()),
            subject_names,
            exam_date: schedule.exam_date.to_string(),
            start_time: schedule.start_time.strftime("%H:%M").to_string(),
            duration_minutes: schedule.duration_seconds / 60,
            require_token: schedule.require_token,
            seb_required: schedule.seb_required,
            view_result: schedule.view_result,
            active_session: schedule.active_session,
            exam_status,
            remaining_seconds,
            student_exam_id,
            bank_ids: eligible_banks,
            blocked_by_seb,
        });
    }

    Ok(output)
}

pub async fn initialize_or_resume_exam(
    student: &Student,
    schedule: &ExamSchedule,
    eligible_bank_ids: &[Uuid],
    ip: Option<String>,
    browser: Option<String>,
) -> laravel::Result<StudentExam> {
    let now = laravel::now().timestamp();

    let existing = StudentExam::query()
        .filter(StudentExam::student_id.eq(student.id))
        .filter(StudentExam::schedule_id.eq(schedule.id))
        .filter(StudentExam::deleted_at.is_null())
        .first()
        .await?;

    if let Some(mut se) = existing {
        if se.status == StudentExamStatus::Finished {
            return Ok(se);
        }

        let started_at = se.started_at.unwrap_or(now);
        let remaining = StudentExam::remaining_from(
            schedule.duration_seconds,
            se.extra_minutes,
            Some(started_at),
            now,
        );

        update!(se {
            status: StudentExamStatus::Progress,
            started_at: Some(started_at),
            last_heartbeat_at: Some(now),
            remaining_seconds: remaining,
            client_ip: ip.or_else(|| se.client_ip.clone()),
            client_browser: browser.or_else(|| se.client_browser.clone()),
        })
        .await?;

        let existing_answer_count = StudentAnswer::query()
            .filter(StudentAnswer::student_exam_id.eq(se.id))
            .filter(StudentAnswer::deleted_at.is_null())
            .count()
            .await?;
        if existing_answer_count == 0 {
            seed_student_answers(&se, schedule, eligible_bank_ids).await?;
        }

        return Ok(se);
    }

    let created = db::transaction(async |_| {
        let se = create!(StudentExam {
            student_id: student.id,
            schedule_id: schedule.id,
            started_at: Some(now),
            remaining_seconds: schedule.duration_seconds,
            extra_minutes: 0,
            status: StudentExamStatus::Progress,
            last_heartbeat_at: Some(now),
            client_ip: ip,
            client_browser: browser,
        })
        .await?;

        seed_student_answers(&se, schedule, eligible_bank_ids).await?;
        Ok::<_, laravel::Error>(se)
    })
    .await?;

    Ok(created)
}

async fn seed_student_answers(
    student_exam: &StudentExam,
    schedule: &ExamSchedule,
    eligible_bank_ids: &[Uuid],
) -> laravel::Result<()> {
    let banks = QuestionBank::query()
        .filter(QuestionBank::id.is_in(eligible_bank_ids))
        .filter(QuestionBank::deleted_at.is_null())
        .get()
        .await?;

    let mut chosen: Vec<(Uuid, Question)> = Vec::new();
    let type_order = parse_type_order(schedule.question_type_order.as_ref());

    for bank in &banks {
        let all_q = Question::query()
            .filter(Question::question_bank_id.eq(bank.id))
            .filter(Question::deleted_at.is_null())
            .with(Question::options.query(|opts| {
                opts.filter(QuestionOption::deleted_at.is_null())
                    .order_by(QuestionOption::sort_order.asc())
            }))
            .order_by(Question::created_at.asc())
            .get()
            .await?;

        let total_quota = bank.total_quota();
        let mut by_type: HashMap<i8, Vec<Question>> = HashMap::new();
        for q in all_q {
            by_type.entry(q.question_type).or_default().push(q);
        }

        let mut types_ordered: Vec<i8> = if type_order.is_empty() {
            vec![1, 2, 3, 4, 5, 6, 7, 8, 9]
        } else {
            type_order.clone()
        };
        for fallback_t in 1..=9 {
            if !types_ordered.contains(&fallback_t) {
                types_ordered.push(fallback_t);
            }
        }

        for qtype in types_ordered {
            let Some(mut bucket) = by_type.remove(&qtype) else {
                continue;
            };
            if schedule.shuffle_questions {
                shuffle_slice(&mut bucket);
            }
            let limit = if total_quota <= 0 {
                bucket.len()
            } else {
                quota_for_type(bank, qtype).max(0) as usize
            };
            for q in bucket.into_iter().take(limit) {
                chosen.push((bank.id, q));
            }
        }
    }

    if schedule.shuffle_questions && schedule.question_type_order.is_none() {
        shuffle_slice(&mut chosen);
    }

    for (idx, (bank_id, q)) in chosen.into_iter().enumerate() {
        let mut opt_ids: Vec<Uuid> = q.options.iter().map(|o| o.id).collect();
        let can_shuffle_opts = schedule.shuffle_options
            && matches!(
                q.question_type,
                question_type::PG | question_type::LISTENING | question_type::PG_COMPLEX
            );
        if can_shuffle_opts {
            shuffle_slice(&mut opt_ids);
        }

        create!(StudentAnswer {
            student_exam_id: student_exam.id,
            question_bank_id: bank_id,
            question_id: q.id,
            student_id: student_exam.student_id,
            schedule_id: schedule.id,
            display_order: (idx + 1) as i32,
            option_order_json: Some(serde_json::json!(opt_ids)),
            answer_payload: None::<String>,
            is_doubtful: false,
            is_correct: false,
            is_answered: false,
            audio_play_count: 0,
        })
        .await?;
    }

    Ok(())
}

fn quota_for_type(bank: &QuestionBank, qtype: i8) -> i32 {
    match qtype {
        question_type::PG => bank.quota_pg,
        question_type::ESSAY => bank.quota_essay,
        question_type::LISTENING => bank.quota_listening,
        question_type::PG_COMPLEX => bank.quota_pg_complex,
        question_type::MATCHING => bank.quota_matching,
        question_type::SHORT_ANSWER => bank.quota_short_answer,
        question_type::ORDERING => bank.quota_ordering,
        question_type::TRUE_FALSE => bank.quota_true_false,
        question_type::AGREE_DISAGREE => bank.quota_agree_disagree,
        _ => 0,
    }
}

fn parse_type_order(raw: Option<&serde_json::Value>) -> Vec<i8> {
    raw.and_then(serde_json::Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(serde_json::Value::as_i64)
                .filter_map(|v| i8::try_from(v).ok())
                .filter(|v| question_type::is_valid(*v))
                .collect()
        })
        .unwrap_or_default()
}

pub fn shuffle_slice<T>(slice: &mut [T]) {
    for i in (1..slice.len()).rev() {
        let j = rand::random_range(0..=i);
        slice.swap(i, j);
    }
}
