use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;

use crate::models::{AuditLog, User, UserRole};
use crate::services::excel::read_sheet_rows;

#[laravel::query]
pub struct UserFilters {
    pub search: Option<String>,
    pub role: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreUserInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email))]
    pub email: String,
    #[validate(required, min_length(6))]
    pub password: Password,
    pub role: UserRole,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUserInput {
    #[validate(required, max_length(255))]
    pub name: String,
    #[transform(lowercase)]
    #[validate(required, email, max_length(255), unique(User::email, ignore = route("user")))]
    pub email: String,
    pub role: UserRole,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ResetUserPasswordInput {
    #[validate(required, min_length(6))]
    pub password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct BulkUserIdsInput {
    #[validate(required, min_items(1))]
    pub ids: Vec<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ImportUsersInput {
    #[validate(required, extensions("xlsx", "xls"), max_kilobytes(10240))]
    pub file: UploadedFile,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateOwnPasswordInput {
    #[validate(required, current_password)]
    pub current_password: Password,
    #[validate(required, min_length(6), confirmed)]
    pub password: Password,
}

pub async fn index(Query(filters): Query<UserFilters>) -> laravel::Result<Page> {
    let mut query = User::query().filter(User::deleted_at.is_null());

    if let Some(search) = filters.search.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        query = query.filter(User::name.contains(search) | User::email.contains(search));
    }

    match filters.role.as_deref() {
        Some("admin") => query = query.filter(User::role.eq(UserRole::Admin)),
        Some("proktor") => query = query.filter(User::role.eq(UserRole::Proktor)),
        Some("guru") => query = query.filter(User::role.eq(UserRole::Guru)),
        _ => {}
    }

    let users = query
        .order_by(User::name.asc())
        .paginate(15)
        .await?
        .with_query_string();

    Ok(inertia::render(
        "Master/Users",
        props! {
            users => users,
            filters => serde_json::json!({
                "search": filters.search.unwrap_or_default(),
                "role": filters.role.unwrap_or_default(),
            }),
        },
    ))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<StoreUserInput>,
) -> laravel::Result<Redirect> {
    let created = create!(User {
        name: form.name.trim(),
        email: &form.email,
        email_verified_at: laravel::now(),
        password: &form.password,
        role: form.role,
        is_active: true,
    })
    .await?;

    AuditLog::record(
        Some(actor.id),
        actor.role.as_str(),
        "staff.create",
        "users",
        Some(created.id.to_string()),
        Some(serde_json::json!({ "email": created.email, "role": created.role.as_str() })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Akun staf berhasil ditambahkan."))
}

pub async fn update(
    Authenticated(actor): Authenticated<User>,
    mut staff: User,
    Valid(form): Valid<UpdateUserInput>,
) -> laravel::Result<Redirect> {
    if staff.id == actor.id && form.role != UserRole::Admin {
        invalid!(role => "Anda tidak dapat menurunkan peran akun Anda sendiri.");
    }

    update!(staff {
        name: form.name.trim(),
        email: &form.email,
        role: form.role,
    })
    .await?;

    AuditLog::record(
        Some(actor.id),
        actor.role.as_str(),
        "staff.update",
        "users",
        Some(staff.id.to_string()),
        None,
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Akun staf berhasil diperbarui."))
}

pub async fn toggle_active(
    Authenticated(actor): Authenticated<User>,
    mut staff: User,
) -> laravel::Result<Redirect> {
    if staff.id == actor.id {
        invalid!(user => "Anda tidak dapat menonaktifkan akun Anda sendiri.");
    }

    let next_state = !staff.is_active;
    update!(staff {
        is_active: next_state,
    })
    .await?;

    AuditLog::record(
        Some(actor.id),
        actor.role.as_str(),
        "staff.toggle_active",
        "users",
        Some(staff.id.to_string()),
        Some(serde_json::json!({ "is_active": next_state })),
        None,
    )
    .await?;

    Ok(Redirect::back().with(
        "status",
        if next_state {
            "Akun staf diaktifkan kembali."
        } else {
            "Akun staf dinonaktifkan."
        },
    ))
}

pub async fn reset_password(
    Authenticated(actor): Authenticated<User>,
    mut staff: User,
    Valid(form): Valid<ResetUserPasswordInput>,
) -> laravel::Result<Redirect> {
    update!(staff {
        password: &form.password,
    })
    .await?;

    AuditLog::record(
        Some(actor.id),
        actor.role.as_str(),
        "staff.reset_password",
        "users",
        Some(staff.id.to_string()),
        None,
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Kata sandi akun staf berhasil direset."))
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    mut staff: User,
) -> laravel::Result<Redirect> {
    if staff.id == actor.id {
        invalid!(user => "Anda tidak dapat menghapus akun Anda sendiri.");
    }

    let id = staff.id.to_string();
    update!(staff {
        is_active: false,
        deleted_at: Some(laravel::now()),
        deleted_by: Some(actor.id),
    })
    .await?;

    AuditLog::record(
        Some(actor.id),
        actor.role.as_str(),
        "staff.delete",
        "users",
        Some(id),
        None,
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Akun staf berhasil dihapus."))
}

pub async fn bulk_delete(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<BulkUserIdsInput>,
) -> laravel::Result<Redirect> {
    let target_ids: Vec<Uuid> = form
        .ids
        .into_iter()
        .filter(|id| *id != actor.id)
        .collect();

    if target_ids.is_empty() {
        invalid!(ids => "Pilih minimal satu akun lain untuk dihapus.");
    }

    let count = target_ids.len();
    update!(User::query().filter(User::id.is_in(&target_ids)) {
        is_active: false,
        deleted_at: Some(laravel::now()),
        deleted_by: Some(actor.id),
    })
    .await?;

    AuditLog::record(
        Some(actor.id),
        actor.role.as_str(),
        "staff.bulk_delete",
        "users",
        None,
        Some(serde_json::json!({ "count": count })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("{count} akun staf berhasil dihapus.")))
}

pub async fn import_excel(
    Authenticated(actor): Authenticated<User>,
    Valid(form): Valid<ImportUsersInput>,
) -> laravel::Result<Redirect> {
    let bytes = form.file.bytes().await?;
    let rows = read_sheet_rows(&bytes)?;
    if rows.is_empty() {
        invalid!(file => "File Excel kosong.");
    }

    let existing: Vec<String> = User::query().pluck(User::email).await?;
    let mut seen: std::collections::HashSet<String> =
        existing.into_iter().map(|e| e.to_ascii_lowercase()).collect();

    let mut imported = 0usize;
    let mut skipped = 0usize;

    for row in &rows {
        let name = row.first().map(|s| s.trim()).unwrap_or_default();
        let email = row
            .get(1)
            .map(|s| s.trim().to_ascii_lowercase())
            .unwrap_or_default();
        let password = row.get(2).map(|s| s.trim()).unwrap_or_default();
        let role = match row
            .get(3)
            .map(|s| s.trim().to_ascii_lowercase())
            .as_deref()
        {
            Some("admin") => UserRole::Admin,
            Some("proktor") => UserRole::Proktor,
            _ => UserRole::Guru,
        };

        if name.is_empty() || email.is_empty() || password.len() < 6 || seen.contains(&email) {
            skipped += 1;
            continue;
        }

        create!(User {
            name,
            email: &email,
            email_verified_at: laravel::now(),
            password,
            role,
            is_active: true,
        })
        .await?;

        seen.insert(email);
        imported += 1;
    }

    AuditLog::record(
        Some(actor.id),
        actor.role.as_str(),
        "staff.import",
        "users",
        None,
        Some(serde_json::json!({ "imported": imported, "skipped": skipped })),
        None,
    )
    .await?;

    Ok(Redirect::back().with(
        "status",
        format!("Import akun staf selesai: {imported} ditambahkan, {skipped} dilewati."),
    ))
}

pub async fn show_password_form() -> Page {
    inertia::render("Account/Password", ())
}

pub async fn update_own_password(
    auth: Auth<User>,
    Valid(form): Valid<UpdateOwnPasswordInput>,
) -> laravel::Result<Redirect> {
    auth.update_password(&form.password).await?;

    Ok(Redirect::back().with("status", "Kata sandi Anda berhasil diperbarui."))
}
