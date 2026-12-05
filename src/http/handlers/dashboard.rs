use laravel::inertia::{self, Page, props};
use laravel::prelude::*;

use crate::models::{
    AuditLog, ExamSchedule, ExamScheduleStatus, ExamToken, Student, StudentStatus, User,
};

#[laravel::auth::page(home)]
pub async fn show(_user: Authenticated<User>) -> laravel::Result<Page> {
    let total_students = Student::query()
        .filter(Student::deleted_at.is_null())
        .count()
        .await?;

    let suspended_students = Student::query()
        .filter(Student::deleted_at.is_null())
        .filter(Student::status.eq(StudentStatus::Suspended))
        .count()
        .await?;

    let total_staff = User::query()
        .filter(User::deleted_at.is_null())
        .filter(User::is_active.eq(true))
        .count()
        .await?;

    let active_schedules = ExamSchedule::query()
        .filter(ExamSchedule::deleted_at.is_null())
        .filter(ExamSchedule::status.eq(ExamScheduleStatus::Active))
        .count()
        .await?;

    let schedules = ExamSchedule::query()
        .filter(ExamSchedule::deleted_at.is_null())
        .order_by(ExamSchedule::exam_date.desc())
        .order_by(ExamSchedule::start_time.asc())
        .limit(8)
        .get()
        .await?;

    let active_token = ExamToken::latest_released().await?;

    let recent_logs = AuditLog::query()
        .order_by(AuditLog::created_at.desc())
        .order_by(AuditLog::id.desc())
        .limit(8)
        .get()
        .await?;

    Ok(inertia::render(
        "Dashboard",
        props! {
            stats => serde_json::json!({
                "active_schedules": active_schedules,
                "total_students": total_students,
                "suspended_students": suspended_students,
                "total_staff": total_staff,
            }),
            schedules => schedules,
            activeToken => active_token,
            recentLogs => recent_logs,
        },
    ))
}
