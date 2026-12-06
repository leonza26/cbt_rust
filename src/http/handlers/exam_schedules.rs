use std::collections::{HashMap, HashSet};

use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::civil;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{
    AuditLog, ExamEvent, ExamSchedule, ExamScheduleStatus, Group, GroupMember, QuestionBank,
    Student, StudentExam, User,
};
use crate::services::exam_engine::SessionStudentRow;
use crate::services::excel::read_sheet_rows;
use crate::services::proctor_hub::{ProctorEvent, proctor_hub};

#[laravel::query]
pub struct ExamScheduleFilters {
    pub search: Option<String>,
    pub event_id: Option<Uuid>,
    pub status: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveExamScheduleInput {
    #[transform(uppercase)]
    #[validate(required, max_length(100))]
    pub alias: String,
    pub event_id: Option<Uuid>,
    #[validate(required)]
    pub exam_date: String,
    #[validate(required)]
    pub start_time: String,
    #[validate(required, min_value(5), max_value(600))]
    pub duration_minutes: i32,
    #[serde(default)]
    #[validate(min_value(0), max_value(600))]
    pub min_test_minutes: i32,
    #[validate(required, min_value(1), max_value(4))]
    pub active_session: i8,
    #[serde(default)]
    pub view_result: bool,
    #[serde(default)]
    pub shuffle_questions: bool,
    #[serde(default)]
    pub shuffle_options: bool,
    #[serde(default)]
    pub require_token: bool,
    #[validate(required, min_value(1), max_value(20))]
    pub max_tab_leaves: i8,
    #[serde(default)]
    pub seb_required: bool,
    #[validate(max_length(255))]
    pub seb_browser_key: Option<String>,
    #[validate(required, min_items(1), each(exists(QuestionBank::id, filter = QuestionBank::deleted_at.is_null())))]
    pub question_bank_ids: Vec<Uuid>,
    #[serde(default)]
    #[validate(each(exists(Group::id, filter = Group::deleted_at.is_null())))]
    pub group_ids: Vec<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ToggleScheduleStatusInput {
    #[validate(required, one_of("inactive", "active", "finished"))]
    pub status: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ChangeSessionInput {
    #[validate(required, min_value(1), max_value(4))]
    pub active_session: i8,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AssignSessionStudentsInput {
    #[validate(required, min_value(1), max_value(4))]
    pub session_number: i8,
    #[validate(required, min_items(1))]
    pub student_ids: Vec<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ImportSessionExcelInput {
    #[validate(required, extensions("xlsx", "xls"), max_kilobytes(10240))]
    pub file: UploadedFile,
}

#[derive(Serialize)]
struct ScheduleBankRefDto {
    id: Uuid,
    code: String,
    subject_name: String,
}

#[derive(Serialize)]
struct ScheduleGroupRefDto {
    id: Uuid,
    name: String,
}

#[derive(Serialize)]
struct ExamScheduleRowDto {
    id: Uuid,
    alias: String,
    event_id: Option<Uuid>,
    event_name: Option<String>,
    exam_date: String,
    start_time: String,
    duration_minutes: i32,
    min_test_minutes: i32,
    status: String,
    active_session: i8,
    view_result: bool,
    shuffle_questions: bool,
    shuffle_options: bool,
    require_token: bool,
    max_tab_leaves: i8,
    seb_required: bool,
    seb_browser_key: Option<String>,
    question_banks: Vec<ScheduleBankRefDto>,
    groups: Vec<ScheduleGroupRefDto>,
    student_exam_count: usize,
}

struct SessionInsertRow {
    schedule_id: Uuid,
    session_number: i8,
    student_id: Uuid,
}

pub async fn index(Query(filters): Query<ExamScheduleFilters>) -> laravel::Result<Page> {
    let mut query = ExamSchedule::query()
        .filter(ExamSchedule::deleted_at.is_null())
        .with((
            ExamSchedule::event,
            ExamSchedule::question_banks.with(QuestionBank::subject),
            ExamSchedule::groups,
        ))
        .with_count(
            ExamSchedule::student_exams.query(|se| se.filter(StudentExam::deleted_at.is_null())),
        );

    if let Some(event_id) = filters.event_id {
        query = query.filter(ExamSchedule::event_id.eq(event_id));
    }

    if let Some(status_str) = filters.status.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        let status = match status_str {
            "active" => ExamScheduleStatus::Active,
            "finished" => ExamScheduleStatus::Finished,
            _ => ExamScheduleStatus::Inactive,
        };
        query = query.filter(ExamSchedule::status.eq(status));
    }

    if let Some(search) = filters.search.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        query = query.filter(ExamSchedule::alias.contains(search));
    }

    let schedules = query
        .order_by(ExamSchedule::exam_date.desc())
        .order_by(ExamSchedule::start_time.asc())
        .paginate(15)
        .await?
        .with_query_string()
        .map(|s| ExamScheduleRowDto {
            id: s.id,
            alias: s.alias.clone(),
            event_id: s.event_id,
            event_name: s.event.as_ref().map(|e| e.name.clone()),
            exam_date: s.exam_date.to_string(),
            start_time: s.start_time.strftime("%H:%M").to_string(),
            duration_minutes: s.duration_seconds / 60,
            min_test_minutes: s.min_test_minutes,
            status: s.status.as_str().to_owned(),
            active_session: s.active_session,
            view_result: s.view_result,
            shuffle_questions: s.shuffle_questions,
            shuffle_options: s.shuffle_options,
            require_token: s.require_token,
            max_tab_leaves: s.max_tab_leaves,
            seb_required: s.seb_required,
            seb_browser_key: s.seb_browser_key.clone(),
            question_banks: s
                .question_banks
                .iter()
                .filter(|b| b.deleted_at.is_none())
                .map(|b| ScheduleBankRefDto {
                    id: b.id,
                    code: b.code.clone(),
                    subject_name: b.subject.name.clone(),
                })
                .collect(),
            groups: s
                .groups
                .iter()
                .filter(|g| g.deleted_at.is_none())
                .map(|g| ScheduleGroupRefDto {
                    id: g.id,
                    name: g.name.clone(),
                })
                .collect(),
            student_exam_count: s.student_exams.count() as usize,
        });

    let events = ExamEvent::query()
        .filter(ExamEvent::deleted_at.is_null())
        .order_by(ExamEvent::name.asc())
        .get()
        .await?;

    let question_banks = QuestionBank::query()
        .filter(QuestionBank::deleted_at.is_null())
        .with(QuestionBank::subject)
        .order_by(QuestionBank::code.asc())
        .get()
        .await?
        .into_iter()
        .map(|b| ScheduleBankRefDto {
            id: b.id,
            code: b.code,
            subject_name: b.subject.name.clone(),
        })
        .collect::<Vec<_>>();

    let groups = Group::query()
        .filter(Group::deleted_at.is_null())
        .order_by(Group::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Exam/Schedules",
        props! {
            schedules => schedules,
            events => events,
            questionBanks => question_banks,
            groups => groups,
            filters => serde_json::json!({
                "search": filters.search.unwrap_or_default(),
                "event_id": filters.event_id.map(|id| id.to_string()).unwrap_or_default(),
                "status": filters.status.unwrap_or_default(),
            }),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<SaveExamScheduleInput>,
) -> laravel::Result<Redirect> {
    if form.min_test_minutes > form.duration_minutes {
        invalid!(min_test_minutes => "Waktu minimal pengerjaan tidak boleh melebihi durasi ujian.");
    }

    let exam_date: civil::Date = form
        .exam_date
        .trim()
        .parse()
        .map_err(|_| laravel::Error::msg("Format tanggal ujian tidak valid (YYYY-MM-DD)."))?;
    let start_time = parse_civil_time(&form.start_time)?;

    let schedule = create!(ExamSchedule {
        alias: &form.alias,
        event_id: form.event_id,
        exam_date,
        start_time,
        duration_seconds: form.duration_minutes * 60,
        min_test_minutes: form.min_test_minutes,
        status: ExamScheduleStatus::Inactive,
        active_session: form.active_session,
        view_result: form.view_result,
        shuffle_questions: form.shuffle_questions,
        shuffle_options: form.shuffle_options,
        require_token: form.require_token,
        max_tab_leaves: form.max_tab_leaves,
        seb_required: form.seb_required,
        seb_browser_key: form
            .seb_browser_key
            .map(|k| k.trim().to_owned())
            .filter(|k| !k.is_empty()),
    })
    .await?;

    schedule.question_banks().sync(&form.question_bank_ids).await?;
    schedule.groups().sync(&form.group_ids).await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "exam_schedule.create",
        "exam_schedules",
        Some(schedule.id.to_string()),
        Some(serde_json::json!({ "alias": schedule.alias })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Jadwal ujian {} berhasil dibuat.", schedule.alias)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut exam_schedule: ExamSchedule,
    Valid(form): Valid<SaveExamScheduleInput>,
) -> laravel::Result<Redirect> {
    if exam_schedule.deleted_at.is_some() {
        laravel::abort!(404);
    }

    if form.min_test_minutes > form.duration_minutes {
        invalid!(min_test_minutes => "Waktu minimal pengerjaan tidak boleh melebihi durasi ujian.");
    }

    let exam_date: civil::Date = form
        .exam_date
        .trim()
        .parse()
        .map_err(|_| laravel::Error::msg("Format tanggal ujian tidak valid (YYYY-MM-DD)."))?;
    let start_time = parse_civil_time(&form.start_time)?;

    update!(exam_schedule {
        alias: &form.alias,
        event_id: form.event_id,
        exam_date,
        start_time,
        duration_seconds: form.duration_minutes * 60,
        min_test_minutes: form.min_test_minutes,
        active_session: form.active_session,
        view_result: form.view_result,
        shuffle_questions: form.shuffle_questions,
        shuffle_options: form.shuffle_options,
        require_token: form.require_token,
        max_tab_leaves: form.max_tab_leaves,
        seb_required: form.seb_required,
        seb_browser_key: form
            .seb_browser_key
            .map(|k| k.trim().to_owned())
            .filter(|k| !k.is_empty()),
    })
    .await?;

    exam_schedule
        .question_banks()
        .sync(&form.question_bank_ids)
        .await?;
    exam_schedule.groups().sync(&form.group_ids).await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "exam_schedule.update",
        "exam_schedules",
        Some(exam_schedule.id.to_string()),
        Some(serde_json::json!({ "alias": exam_schedule.alias })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Jadwal {} berhasil diperbarui.", exam_schedule.alias)))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut exam_schedule: ExamSchedule,
) -> laravel::Result<Redirect> {
    if exam_schedule.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let id = exam_schedule.id;
    let alias = exam_schedule.alias.clone();

    update!(exam_schedule {
        deleted_at: Some(laravel::now()),
        deleted_by: Some(user.id),
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "exam_schedule.delete",
        "exam_schedules",
        Some(id.to_string()),
        Some(serde_json::json!({ "alias": alias })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Jadwal ujian berhasil dihapus."))
}

pub async fn toggle_status(
    Authenticated(user): Authenticated<User>,
    mut exam_schedule: ExamSchedule,
    Valid(form): Valid<ToggleScheduleStatusInput>,
) -> laravel::Result<Redirect> {
    if exam_schedule.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let next_status = match form.status.as_str() {
        "active" => ExamScheduleStatus::Active,
        "finished" => ExamScheduleStatus::Finished,
        _ => ExamScheduleStatus::Inactive,
    };

    update!(exam_schedule { status: next_status }).await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "exam_schedule.status",
        "exam_schedules",
        Some(exam_schedule.id.to_string()),
        Some(serde_json::json!({ "status": form.status })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Status jadwal {} diubah menjadi {}.", exam_schedule.alias, form.status)))
}

pub async fn change_session(
    Authenticated(user): Authenticated<User>,
    mut exam_schedule: ExamSchedule,
    Valid(form): Valid<ChangeSessionInput>,
) -> laravel::Result<Redirect> {
    if exam_schedule.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let mut started_map = exam_schedule
        .session_started_at
        .as_ref()
        .and_then(|v| v.as_object().cloned())
        .unwrap_or_default();
    started_map.insert(
        form.active_session.to_string(),
        serde_json::Value::String(laravel::now().to_string()),
    );

    update!(exam_schedule {
        active_session: form.active_session,
        session_started_at: Some(serde_json::Value::Object(started_map)),
    })
    .await?;

    proctor_hub().publish(ProctorEvent {
        kind: "session_changed".to_owned(),
        schedule_id: exam_schedule.id,
        student_id: None,
        student_name: None,
        exam_number: None,
        message: format!("Sesi aktif dialihkan ke Sesi {}", form.active_session),
        severity: "info".to_owned(),
        timestamp: ProctorEvent::now_label(),
    });

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "exam_schedule.session",
        "exam_schedules",
        Some(exam_schedule.id.to_string()),
        Some(serde_json::json!({ "active_session": form.active_session })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Sesi aktif diubah ke Sesi {}.", form.active_session)))
}

pub async fn sessions(exam_schedule: ExamSchedule) -> laravel::Result<Page> {
    if exam_schedule.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let full = ExamSchedule::query()
        .with(ExamSchedule::groups)
        .find_or_fail(exam_schedule.id)
        .await?;

    let sched_id = full.id;
    let assigned_rows = db::query!(
        "SELECT student_id, session_number FROM schedule_session_students WHERE schedule_id = {sched_id}"
    )
    .select_as::<SessionStudentRow>()
    .await?;
    let assigned_map: HashMap<Uuid, i8> = assigned_rows
        .into_iter()
        .map(|r| (r.student_id, r.session_number))
        .collect();

    let students = eligible_pool_students(&full).await?;

    let student_rows = students
        .into_iter()
        .map(|s| {
            let assigned = assigned_map.get(&s.id).copied();
            serde_json::json!({
                "id": s.id,
                "exam_number": s.exam_number,
                "name": s.name,
                "department_name": s.department.name,
                "default_session": s.session_number,
                "assigned_session": assigned,
            })
        })
        .collect::<Vec<_>>();

    Ok(inertia::render(
        "Exam/ScheduleSessions",
        props! {
            schedule => serde_json::json!({
                "id": full.id,
                "alias": full.alias,
                "active_session": full.active_session,
            }),
            students => student_rows,
            hasExplicitAssignments => !assigned_map.is_empty(),
        },
    ))
}

pub async fn assign_session_students(
    Authenticated(user): Authenticated<User>,
    exam_schedule: ExamSchedule,
    Valid(form): Valid<AssignSessionStudentsInput>,
) -> laravel::Result<Redirect> {
    if exam_schedule.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let sched_id = exam_schedule.id;
    let sess = form.session_number;
    let ids = form.student_ids;

    db::transaction(async |_| {
        db::query!(
            "DELETE FROM schedule_session_students WHERE schedule_id = {sched_id} AND student_id IN ({...ids})"
        )
        .delete()
        .await?;

        let rows: Vec<SessionInsertRow> = ids
            .iter()
            .map(|sid| SessionInsertRow {
                schedule_id: sched_id,
                session_number: sess,
                student_id: *sid,
            })
            .collect();

        db::query!(
            "INSERT INTO schedule_session_students (schedule_id, session_number, student_id) VALUES {...rows(schedule_id, session_number, student_id)}"
        )
        .insert()
        .await?;

        Ok::<_, laravel::Error>(())
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "exam_schedule.assign_sessions",
        "exam_schedules",
        Some(sched_id.to_string()),
        Some(serde_json::json!({ "session": sess, "count": ids.len() })),
        None,
    )
    .await?;

    Ok(Redirect::back().with(
        "status",
        format!("{} peserta ditempatkan ke Sesi {sess}.", ids.len()),
    ))
}

pub async fn sync_default_sessions(
    Authenticated(user): Authenticated<User>,
    exam_schedule: ExamSchedule,
) -> laravel::Result<Redirect> {
    if exam_schedule.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let full = ExamSchedule::query()
        .with(ExamSchedule::groups)
        .find_or_fail(exam_schedule.id)
        .await?;
    let students = eligible_pool_students(&full).await?;
    let sched_id = full.id;

    let count = students.len();
    db::transaction(async |_| {
        db::query!("DELETE FROM schedule_session_students WHERE schedule_id = {sched_id}")
            .delete()
            .await?;

        if !students.is_empty() {
            let rows: Vec<SessionInsertRow> = students
                .iter()
                .map(|s| SessionInsertRow {
                    schedule_id: sched_id,
                    session_number: (s.session_number.clamp(1, 4)) as i8,
                    student_id: s.id,
                })
                .collect();

            db::query!(
                "INSERT INTO schedule_session_students (schedule_id, session_number, student_id) VALUES {...rows(schedule_id, session_number, student_id)}"
            )
            .insert()
            .await?;
        }
        Ok::<_, laravel::Error>(())
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "exam_schedule.sync_default_sessions",
        "exam_schedules",
        Some(sched_id.to_string()),
        Some(serde_json::json!({ "count": count })),
        None,
    )
    .await?;

    Ok(Redirect::back().with(
        "status",
        format!("{count} peserta disalin dari sesi profil default."),
    ))
}

pub async fn import_sessions_excel(
    Authenticated(user): Authenticated<User>,
    exam_schedule: ExamSchedule,
    Valid(form): Valid<ImportSessionExcelInput>,
) -> laravel::Result<Redirect> {
    if exam_schedule.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let bytes = form.file.bytes().await?;
    let rows = read_sheet_rows(&bytes)?;

    let students = Student::query()
        .filter(Student::deleted_at.is_null())
        .get()
        .await?;
    let by_exam_no: HashMap<String, Uuid> = students
        .into_iter()
        .map(|s| (s.exam_number.to_ascii_uppercase(), s.id))
        .collect();

    let sched_id = exam_schedule.id;
    let mut inserts: Vec<SessionInsertRow> = Vec::new();
    let mut target_ids: Vec<Uuid> = Vec::new();

    for row in rows {
        let exam_no = row.first().map(String::as_str).unwrap_or("").trim();
        if exam_no.is_empty() {
            continue;
        }
        let Some(&sid) = by_exam_no.get(&exam_no.to_ascii_uppercase()) else {
            continue;
        };
        let sess = row
            .get(1)
            .and_then(|s| s.trim().parse::<i8>().ok())
            .unwrap_or(1)
            .clamp(1, 4);
        if !target_ids.contains(&sid) {
            target_ids.push(sid);
            inserts.push(SessionInsertRow {
                schedule_id: sched_id,
                session_number: sess,
                student_id: sid,
            });
        }
    }

    if !inserts.is_empty() {
        db::transaction(async |_| {
            db::query!(
                "DELETE FROM schedule_session_students WHERE schedule_id = {sched_id} AND student_id IN ({...target_ids})"
            )
            .delete()
            .await?;

            db::query!(
                "INSERT INTO schedule_session_students (schedule_id, session_number, student_id) VALUES {...inserts(schedule_id, session_number, student_id)}"
            )
            .insert()
            .await?;

            Ok::<_, laravel::Error>(())
        })
        .await?;
    }

    let count = inserts.len();
    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "exam_schedule.import_sessions",
        "exam_schedules",
        Some(sched_id.to_string()),
        Some(serde_json::json!({ "imported": count })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("{count} penempatan sesi peserta diimpor dari Excel.")))
}

async fn eligible_pool_students(schedule: &ExamSchedule) -> laravel::Result<Vec<Student>> {
    let mut query = Student::query()
        .filter(Student::deleted_at.is_null())
        .with(Student::department);

    let group_ids: Vec<Uuid> = schedule
        .groups
        .iter()
        .filter(|g| g.deleted_at.is_none())
        .map(|g| g.id)
        .collect();

    if !group_ids.is_empty() {
        let member_ids: HashSet<Uuid> = GroupMember::query()
            .filter(GroupMember::group_id.is_in(&group_ids))
            .filter(GroupMember::deleted_at.is_null())
            .get()
            .await?
            .into_iter()
            .map(|m| m.student_id)
            .collect();
        if member_ids.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<Uuid> = member_ids.into_iter().collect();
        query = query.filter(Student::id.is_in(ids));
    }

    query
        .order_by(Student::exam_number.asc())
        .get()
        .await
}

fn parse_civil_time(raw: &str) -> laravel::Result<civil::Time> {
    let trimmed = raw.trim();
    let normalized = if trimmed.len() == 5 {
        format!("{trimmed}:00")
    } else {
        trimmed.to_owned()
    };
    normalized
        .parse()
        .map_err(|_| laravel::Error::msg("Format jam mulai tidak valid (HH:MM)."))
}
