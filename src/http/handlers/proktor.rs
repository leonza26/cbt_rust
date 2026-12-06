use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::http::sse::{Event, EventStream};
use laravel::inertia::{self, Page, props};
use laravel::model::update;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Dates;
use serde::Serialize;

use crate::models::{
    AuditLog, ExamResult, ExamSchedule, ExamToken, GroupMember, SchoolProfile, Setting, Student,
    StudentAnswer, StudentExam, StudentExamStatus, StudentStatus, User,
};
use crate::services::exam_engine::SessionStudentRow;
use crate::services::proctor_hub::{ProctorEvent, proctor_hub};
use crate::services::scoring::finalize_and_score_exam;

#[laravel::query]
pub struct MonitorQuery {
    pub schedule_id: Option<Uuid>,
    pub session: Option<i8>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ExtraTimeInput {
    #[validate(required, min_value(1), max_value(120))]
    pub minutes: i32,
}

#[laravel::input]
#[validate(authenticated)]
pub struct BulkStudentIdsInput {
    #[validate(required, min_items(1))]
    pub student_ids: Vec<Uuid>,
}

#[derive(Debug, db::FromRow)]
struct AnswerProgressRow {
    student_exam_id: Uuid,
    answered: i64,
    total: i64,
}

#[derive(Serialize)]
pub struct MonitorStudentRowDto {
    student_exam_id: Option<Uuid>,
    student_id: Uuid,
    exam_number: String,
    name: String,
    department_name: String,
    session_number: i32,
    live_status: String,
    answered_count: i64,
    total_questions: i64,
    remaining_seconds: i32,
    extra_minutes: i32,
    tab_leave_count: i32,
    max_tab_leaves: i8,
    client_ip: String,
    client_browser: String,
    antiblock: bool,
    block_reason: Option<String>,
}

#[derive(Serialize)]
pub struct MonitorCountsDto {
    total: usize,
    online: usize,
    idle: usize,
    tab_warning: usize,
    blocked: usize,
    finished: usize,
    not_started: usize,
}

#[derive(Serialize)]
pub struct MonitorSnapshot {
    schedule_id: Uuid,
    schedule_alias: String,
    active_session: i8,
    selected_session: i8,
    counts: MonitorCountsDto,
    rows: Vec<MonitorStudentRowDto>,
    recent_alerts: Vec<ProctorEvent>,
}

pub async fn monitor(Query(query): Query<MonitorQuery>) -> laravel::Result<Page> {
    let schedules = ExamSchedule::query()
        .filter(ExamSchedule::deleted_at.is_null())
        .with(ExamSchedule::event)
        .order_by(ExamSchedule::exam_date.desc())
        .order_by(ExamSchedule::start_time.asc())
        .get()
        .await?;

    let selected = query
        .schedule_id
        .and_then(|id| schedules.iter().find(|s| s.id == id))
        .or_else(|| {
            schedules
                .iter()
                .find(|s| s.status == crate::models::ExamScheduleStatus::Active)
        })
        .or_else(|| schedules.first());

    let snapshot = if let Some(sched) = selected {
        Some(build_snapshot(sched.id, query.session).await?)
    } else {
        None
    };

    let active_token = ExamToken::active_valid().await?;

    let schedule_options = schedules
        .iter()
        .map(|s| {
            serde_json::json!({
                "id": s.id,
                "alias": s.alias,
                "event_name": s.event.as_ref().map(|e| e.name.clone()),
                "status": s.status.as_str(),
                "active_session": s.active_session,
            })
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Proktor/Monitor",
        props! {
            schedules => schedule_options,
            snapshot => snapshot,
            activeToken => active_token,
        },
    ))
}

pub async fn snapshot(
    exam_schedule: ExamSchedule,
    Query(query): Query<MonitorQuery>,
) -> laravel::Result<Json<MonitorSnapshot>> {
    if exam_schedule.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let snap = build_snapshot(exam_schedule.id, query.session).await?;
    Ok(Json(snap))
}

pub async fn stream(exam_schedule: ExamSchedule) -> laravel::Result<EventStream> {
    if exam_schedule.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let schedule_id = exam_schedule.id;
    let mut rx = proctor_hub().subscribe(schedule_id);

    Ok(EventStream::channel(async move |sender| {
        sender
            .send(Event::new(
                "connected",
                Json(serde_json::json!({ "schedule_id": schedule_id })),
            ))
            .await?;

        loop {
            tokio::select! {
                recv = rx.recv() => {
                    match recv {
                        Ok(evt) => {
                            sender.send(Event::new("proctor", Json(&evt))).await?;
                        }
                        Err(tokio::sync::broadcast::error::RecvError::Lagged(_)) => continue,
                        Err(tokio::sync::broadcast::error::RecvError::Closed) => break,
                    }
                }
                () = tokio::time::sleep(std::time::Duration::from_secs(20)) => {
                    sender.send(Event::new("ping", "ok")).await?;
                }
            }
        }

        Ok(())
    }))
}

pub async fn release_token(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let settings = Setting::exam_global().await?;
    let token = ExamToken::release_new(user.id, settings.token_ttl_seconds).await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "token.release",
        "exam_tokens",
        Some(token.id.to_string()),
        Some(serde_json::json!({ "token": token.token })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Token ujian {} berhasil dirilis.", token.token)))
}

pub async fn revoke_token(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    ExamToken::revoke_all().await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "token.revoke",
        "exam_tokens",
        None,
        None,
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Token aktif berhasil ditarik."))
}

pub async fn add_extra_time(
    Authenticated(user): Authenticated<User>,
    mut student_exam: StudentExam,
    Valid(form): Valid<ExtraTimeInput>,
) -> laravel::Result<Redirect> {
    if student_exam.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let schedule = ExamSchedule::find_or_fail(student_exam.schedule_id).await?;
    let stu = Student::find_or_fail(student_exam.student_id).await?;

    let new_extra = student_exam.extra_minutes + form.minutes;
    let new_remaining = StudentExam::remaining_from(
        schedule.duration_seconds,
        new_extra,
        student_exam.started_at,
        laravel::now().timestamp(),
    );

    update!(student_exam {
        extra_minutes: new_extra,
        remaining_seconds: new_remaining,
    })
    .await?;

    proctor_hub().publish(ProctorEvent {
        kind: "extra_time".to_owned(),
        schedule_id: schedule.id,
        student_id: Some(stu.id),
        student_name: Some(stu.name.clone()),
        exam_number: Some(stu.exam_number.clone()),
        message: format!("Ditambah +{} menit oleh proktor.", form.minutes),
        severity: "info".to_owned(),
        timestamp: ProctorEvent::now_label(),
    });

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "student_exam.extra_time",
        "student_exams",
        Some(student_exam.id.to_string()),
        Some(serde_json::json!({ "added_minutes": form.minutes, "student_id": stu.id })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Tambahan +{} menit diberikan untuk {}.", form.minutes, stu.name)))
}

pub async fn force_finish(
    Authenticated(user): Authenticated<User>,
    mut student_exam: StudentExam,
) -> laravel::Result<Redirect> {
    if student_exam.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let schedule = ExamSchedule::find_or_fail(student_exam.schedule_id).await?;
    let stu = Student::find_or_fail(student_exam.student_id).await?;

    finalize_and_score_exam(&mut student_exam, &schedule).await?;

    proctor_hub().publish(ProctorEvent {
        kind: "finished".to_owned(),
        schedule_id: schedule.id,
        student_id: Some(stu.id),
        student_name: Some(stu.name.clone()),
        exam_number: Some(stu.exam_number.clone()),
        message: "Ujian ditutup paksa oleh proktor dan nilai dihitung.".to_owned(),
        severity: "warning".to_owned(),
        timestamp: ProctorEvent::now_label(),
    });

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "student_exam.force_finish",
        "student_exams",
        Some(student_exam.id.to_string()),
        Some(serde_json::json!({ "student_id": stu.id })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Ujian {} ditutup paksa.", stu.name)))
}

pub async fn reset_exam(
    Authenticated(user): Authenticated<User>,
    mut student_exam: StudentExam,
) -> laravel::Result<Redirect> {
    if student_exam.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let se_id = student_exam.id;
    let stu_id = student_exam.student_id;
    let sched_id = student_exam.schedule_id;
    let stu = Student::find_or_fail(stu_id).await?;
    let now = laravel::now();

    db::transaction(async |_| {
        update!(ExamResult::query()
            .filter(ExamResult::student_exam_id.eq(se_id))
            .filter(ExamResult::deleted_at.is_null())
        {
            deleted_at: Some(now.clone()),
            deleted_by: Some(user.id),
        })
        .await?;

        update!(StudentAnswer::query()
            .filter(StudentAnswer::student_exam_id.eq(se_id))
            .filter(StudentAnswer::deleted_at.is_null())
        {
            deleted_at: Some(now.clone()),
            deleted_by: Some(user.id),
        })
        .await?;

        update!(student_exam {
            deleted_at: Some(now),
            deleted_by: Some(user.id),
        })
        .await?;

        update!(Student::query().filter(Student::id.eq(stu_id)) {
            session_token_hash: None::<String>,
            status: StudentStatus::Active,
            block_reason: None::<String>,
        })
        .await?;

        Ok::<_, laravel::Error>(())
    })
    .await?;

    proctor_hub().publish(ProctorEvent {
        kind: "reset".to_owned(),
        schedule_id: sched_id,
        student_id: Some(stu_id),
        student_name: Some(stu.name.clone()),
        exam_number: Some(stu.exam_number.clone()),
        message: "Riwayat ujian direset oleh proktor untuk ujian ulang.".to_owned(),
        severity: "warning".to_owned(),
        timestamp: ProctorEvent::now_label(),
    });

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "student_exam.reset",
        "student_exams",
        Some(se_id.to_string()),
        Some(serde_json::json!({ "student_id": stu_id, "schedule_id": sched_id })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Ujian peserta {} berhasil direset.", stu.name)))
}

pub async fn bulk_unblock(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<BulkStudentIdsInput>,
) -> laravel::Result<Redirect> {
    let count = form.student_ids.len();

    update!(Student::query().filter(Student::id.is_in(&form.student_ids)) {
        status: StudentStatus::Active,
        block_reason: None::<String>,
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "student.bulk_unblock",
        "students",
        None,
        Some(serde_json::json!({ "count": count })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("{count} peserta berhasil dibuka kembali blokirnya.")))
}

pub async fn attendance(
    Authenticated(user): Authenticated<User>,
    exam_schedule: ExamSchedule,
    Query(query): Query<MonitorQuery>,
) -> laravel::Result<Page> {
    if exam_schedule.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let snap = build_snapshot(exam_schedule.id, query.session).await?;
    let full = ExamSchedule::query()
        .with(ExamSchedule::event)
        .find_or_fail(exam_schedule.id)
        .await?;
    let profile = SchoolProfile::active().await?;

    Ok(inertia::render(
        "Proktor/Attendance",
        props! {
            schedule => serde_json::json!({
                "id": full.id,
                "alias": full.alias,
                "event_name": full.event.as_ref().map(|e| e.name.clone()),
                "exam_date": full.exam_date.to_string(),
                "start_time": full.start_time.strftime("%H:%M").to_string(),
                "duration_minutes": full.duration_seconds / 60,
                "active_session": full.active_session,
            }),
            snapshot => snap,
            profile => profile,
            proctorName => user.name,
        },
    ))
}

async fn build_snapshot(
    schedule_id: Uuid,
    requested_session: Option<i8>,
) -> laravel::Result<MonitorSnapshot> {
    let schedule = ExamSchedule::query()
        .with(ExamSchedule::groups)
        .find_or_fail(schedule_id)
        .await?;

    let selected_session = requested_session.unwrap_or(schedule.active_session).clamp(1, 4);

    let assigned_rows = db::query!(
        "SELECT student_id, session_number FROM schedule_session_students WHERE schedule_id = {schedule_id}"
    )
    .select_as::<SessionStudentRow>()
    .await?;

    let assigned_by_student: HashMap<Uuid, i8> = assigned_rows
        .into_iter()
        .map(|r| (r.student_id, r.session_number))
        .collect();

    let group_ids: Vec<Uuid> = schedule
        .groups
        .iter()
        .filter(|g| g.deleted_at.is_none())
        .map(|g| g.id)
        .collect();

    let mut stu_query = Student::query()
        .filter(Student::deleted_at.is_null())
        .with(Student::department);

    if !group_ids.is_empty() {
        let member_ids: HashSet<Uuid> = GroupMember::query()
            .filter(GroupMember::group_id.is_in(&group_ids))
            .filter(GroupMember::deleted_at.is_null())
            .get()
            .await?
            .into_iter()
            .map(|m| m.student_id)
            .collect();
        if !member_ids.is_empty() {
            let ids: Vec<Uuid> = member_ids.into_iter().collect();
            stu_query = stu_query.filter(Student::id.is_in(ids));
        } else {
            return Ok(empty_snapshot(&schedule, selected_session));
        }
    }

    let all_students = stu_query
        .order_by(Student::exam_number.asc())
        .get()
        .await?;

    let session_students: Vec<Student> = all_students
        .into_iter()
        .filter(|s| {
            if assigned_by_student.is_empty() {
                s.session_number == selected_session as i32
            } else {
                assigned_by_student.get(&s.id).copied() == Some(selected_session)
            }
        })
        .collect();

    let student_exams: HashMap<Uuid, StudentExam> = StudentExam::query()
        .filter(StudentExam::schedule_id.eq(schedule_id))
        .filter(StudentExam::deleted_at.is_null())
        .get()
        .await?
        .into_iter()
        .map(|se| (se.student_id, se))
        .collect();

    let progress_rows = db::query!(
        "SELECT student_exam_id, CAST(COALESCE(SUM(CASE WHEN is_answered THEN 1 ELSE 0 END), 0) AS SIGNED) AS answered, COUNT(*) AS total FROM student_answers WHERE schedule_id = {schedule_id} AND deleted_at IS NULL GROUP BY student_exam_id"
    )
    .select_as::<AnswerProgressRow>()
    .await?;

    let progress_map: HashMap<Uuid, (i64, i64)> = progress_rows
        .into_iter()
        .map(|r| (r.student_exam_id, (r.answered, r.total)))
        .collect();

    let now = laravel::now().timestamp();
    let mut counts = MonitorCountsDto {
        total: session_students.len(),
        online: 0,
        idle: 0,
        tab_warning: 0,
        blocked: 0,
        finished: 0,
        not_started: 0,
    };

    let rows: Vec<MonitorStudentRowDto> = session_students
        .into_iter()
        .map(|s| {
            let se = student_exams.get(&s.id);
            let (answered_count, total_questions) = se
                .and_then(|e| progress_map.get(&e.id).copied())
                .unwrap_or((0, 0));
            let remaining_seconds = se
                .map(|e| e.compute_remaining_seconds(&schedule, now))
                .unwrap_or(schedule.duration_seconds);
            let extra_minutes = se.map_or(0, |e| e.extra_minutes);
            let tab_leave_count = se.map_or(0, |e| e.tab_leave_count);

            let live_status = if s.status == StudentStatus::Suspended {
                counts.blocked += 1;
                "blocked"
            } else if let Some(e) = se {
                match e.status {
                    StudentExamStatus::Finished => {
                        counts.finished += 1;
                        "finished"
                    }
                    StudentExamStatus::Progress => {
                        let is_idle = e
                            .last_heartbeat_at
                            .is_some_and(|hb| hb.diff_in_seconds(&now) > 45);
                        if is_idle {
                            counts.idle += 1;
                            "idle"
                        } else {
                            counts.online += 1;
                            "online"
                        }
                    }
                    StudentExamStatus::Standby => {
                        counts.not_started += 1;
                        "standby"
                    }
                }
            } else if s.session_token_hash.is_some() {
                counts.not_started += 1;
                "standby"
            } else {
                counts.not_started += 1;
                "not_started"
            };

            if tab_leave_count > 0 && s.status == StudentStatus::Active {
                counts.tab_warning += 1;
            }

            MonitorStudentRowDto {
                student_exam_id: se.map(|e| e.id),
                student_id: s.id,
                exam_number: s.exam_number,
                name: s.name,
                department_name: s.department.name.clone(),
                session_number: assigned_by_student
                    .get(&s.id)
                    .map_or(s.session_number, |v| *v as i32),
                live_status: live_status.to_owned(),
                answered_count,
                total_questions,
                remaining_seconds,
                extra_minutes,
                tab_leave_count,
                max_tab_leaves: schedule.max_tab_leaves,
                client_ip: se.and_then(|e| e.client_ip.clone()).unwrap_or_default(),
                client_browser: se
                    .and_then(|e| e.client_browser.clone())
                    .unwrap_or_default(),
                antiblock: s.antiblock,
                block_reason: s.block_reason,
            }
        })
        .collect();

    Ok(MonitorSnapshot {
        schedule_id,
        schedule_alias: schedule.alias,
        active_session: schedule.active_session,
        selected_session,
        counts,
        rows,
        recent_alerts: proctor_hub().recent_alerts(schedule_id),
    })
}

fn empty_snapshot(schedule: &ExamSchedule, selected_session: i8) -> MonitorSnapshot {
    MonitorSnapshot {
        schedule_id: schedule.id,
        schedule_alias: schedule.alias.clone(),
        active_session: schedule.active_session,
        selected_session,
        counts: MonitorCountsDto {
            total: 0,
            online: 0,
            idle: 0,
            tab_warning: 0,
            blocked: 0,
            finished: 0,
            not_started: 0,
        },
        rows: Vec::new(),
        recent_alerts: proctor_hub().recent_alerts(schedule.id),
    }
}
