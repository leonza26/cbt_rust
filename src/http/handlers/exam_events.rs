use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Dates;
use serde::Serialize;

use crate::models::{AuditLog, ExamEvent, ExamSchedule, User};

#[laravel::query]
pub struct ExamEventFilters {
    pub search: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveExamEventInput {
    #[validate(required, max_length(255))]
    pub name: String,
}

#[derive(Serialize)]
struct ExamEventRowDto {
    id: Uuid,
    name: String,
    schedule_count: usize,
    created_at: String,
}

pub async fn index(Query(filters): Query<ExamEventFilters>) -> laravel::Result<Page> {
    let mut query = ExamEvent::query()
        .filter(ExamEvent::deleted_at.is_null())
        .with_count(ExamEvent::schedules.query(|s| s.filter(ExamSchedule::deleted_at.is_null())));

    if let Some(search) = filters.search.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        query = query.filter(ExamEvent::name.contains(search));
    }

    let events = query
        .order_by(ExamEvent::created_at.desc())
        .paginate(15)
        .await?
        .with_query_string()
        .map(|ev| ExamEventRowDto {
            id: ev.id,
            name: ev.name.clone(),
            schedule_count: ev.schedules.count() as usize,
            created_at: ev.created_at.format("%d %b %Y"),
        });

    Ok(inertia::render(
        "Exam/Events",
        props! {
            events => events,
            filters => serde_json::json!({
                "search": filters.search.unwrap_or_default(),
            }),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<SaveExamEventInput>,
) -> laravel::Result<Redirect> {
    let created = create!(ExamEvent {
        name: form.name.trim(),
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "exam_event.create",
        "exam_events",
        Some(created.id.to_string()),
        Some(serde_json::json!({ "name": created.name })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Event ujian {} berhasil dibuat.", created.name)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut exam_event: ExamEvent,
    Valid(form): Valid<SaveExamEventInput>,
) -> laravel::Result<Redirect> {
    if exam_event.deleted_at.is_some() {
        laravel::abort!(404);
    }

    update!(exam_event {
        name: form.name.trim(),
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "exam_event.update",
        "exam_events",
        Some(exam_event.id.to_string()),
        Some(serde_json::json!({ "name": exam_event.name })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Event ujian berhasil diperbarui."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut exam_event: ExamEvent,
) -> laravel::Result<Redirect> {
    if exam_event.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let event_id = exam_event.id;
    let name = exam_event.name.clone();

    update!(ExamSchedule::query().filter(ExamSchedule::event_id.eq(event_id)) {
        event_id: None::<Uuid>,
    })
    .await?;

    update!(exam_event {
        deleted_at: Some(laravel::now()),
        deleted_by: Some(user.id),
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "exam_event.delete",
        "exam_events",
        Some(event_id.to_string()),
        Some(serde_json::json!({ "name": name })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Event ujian berhasil dihapus."))
}
