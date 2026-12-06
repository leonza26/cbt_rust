use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{AdaptiveQuestionBank, AuditLog, Subject, User};

#[laravel::query]
pub struct AdaptiveBankFilters {
    pub search: Option<String>,
    pub subject_id: Option<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveAdaptiveBank {
    #[transform(uppercase)]
    #[validate(required, max_length(100))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(required, exists(Subject::id, filter = Subject::deleted_at.is_null()))]
    pub subject_id: Uuid,
    #[validate(required, min_value(1), max_value(500))]
    pub max_pg: i32,
}

#[derive(Serialize)]
struct AdaptiveBankRowDto {
    id: Uuid,
    subject_id: Uuid,
    subject_code: String,
    subject_name: String,
    code: String,
    name: String,
    max_pg: i32,
}

pub async fn index(Query(filters): Query<AdaptiveBankFilters>) -> laravel::Result<Page> {
    let mut query = AdaptiveQuestionBank::query()
        .filter(AdaptiveQuestionBank::deleted_at.is_null())
        .with(AdaptiveQuestionBank::subject);

    if let Some(subject_id) = filters.subject_id {
        query = query.filter(AdaptiveQuestionBank::subject_id.eq(subject_id));
    }

    if let Some(search) = filters.search.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        query = query
            .filter(AdaptiveQuestionBank::code.contains(search) | AdaptiveQuestionBank::name.contains(search));
    }

    let banks = query
        .order_by(AdaptiveQuestionBank::code.asc())
        .paginate(15)
        .await?
        .with_query_string()
        .map(|b| AdaptiveBankRowDto {
            id: b.id,
            subject_id: b.subject_id,
            subject_code: b.subject.code.clone(),
            subject_name: b.subject.name.clone(),
            code: b.code.clone(),
            name: b.name.clone(),
            max_pg: b.max_pg,
        });

    let subjects = Subject::query()
        .filter(Subject::deleted_at.is_null())
        .order_by(Subject::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "BankSoal/Adaptive",
        props! {
            banks => banks,
            subjects => subjects,
            filters => serde_json::json!({
                "search": filters.search.unwrap_or_default(),
                "subject_id": filters.subject_id.map(|id| id.to_string()).unwrap_or_default(),
            }),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<SaveAdaptiveBank>,
) -> laravel::Result<Redirect> {
    if AdaptiveQuestionBank::query()
        .filter(AdaptiveQuestionBank::deleted_at.is_null())
        .filter(AdaptiveQuestionBank::code.eq(&form.code))
        .exists()
        .await?
    {
        invalid!(code => "Kode bank soal adaptif sudah digunakan.");
    }

    let created = create!(AdaptiveQuestionBank {
        subject_id: form.subject_id,
        code: &form.code,
        name: &form.name,
        max_pg: form.max_pg,
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "adaptive_bank.create",
        "adaptive_question_banks",
        Some(created.id.to_string()),
        Some(serde_json::json!({ "code": created.code })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Bank adaptif {} berhasil ditambahkan.", created.code)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut bank: AdaptiveQuestionBank,
    Valid(form): Valid<SaveAdaptiveBank>,
) -> laravel::Result<Redirect> {
    if bank.deleted_at.is_some() {
        laravel::abort!(404);
    }

    if AdaptiveQuestionBank::query()
        .filter(AdaptiveQuestionBank::deleted_at.is_null())
        .filter(AdaptiveQuestionBank::code.eq(&form.code))
        .filter(AdaptiveQuestionBank::id.ne(bank.id))
        .exists()
        .await?
    {
        invalid!(code => "Kode bank soal adaptif sudah dipakai.");
    }

    update!(bank {
        subject_id: form.subject_id,
        code: &form.code,
        name: &form.name,
        max_pg: form.max_pg,
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "adaptive_bank.update",
        "adaptive_question_banks",
        Some(bank.id.to_string()),
        Some(serde_json::json!({ "code": bank.code })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Bank adaptif {} berhasil diperbarui.", bank.code)))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut bank: AdaptiveQuestionBank,
) -> laravel::Result<Redirect> {
    if bank.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let id = bank.id.to_string();
    let code = bank.code.clone();

    update!(bank {
        deleted_at: Some(laravel::now()),
        deleted_by: Some(user.id),
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "adaptive_bank.delete",
        "adaptive_question_banks",
        Some(id),
        Some(serde_json::json!({ "code": code })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Bank adaptif berhasil dihapus."))
}
