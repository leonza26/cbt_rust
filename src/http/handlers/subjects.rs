use std::collections::HashMap;

use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;

use crate::models::{AuditLog, Department, Religion, Subject, User, UserRole};
use crate::services::excel::read_sheet_rows;

#[laravel::query]
pub struct SubjectFilters {
    pub search: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveSubject {
    #[transform(uppercase)]
    #[validate(required, max_length(50))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[serde(default)]
    pub all_departments: bool,
    pub religion_id: Option<Uuid>,
    #[serde(default)]
    #[validate(each(exists(Department::id, filter = Department::deleted_at.is_null())))]
    pub department_ids: Vec<Uuid>,
    #[serde(default)]
    #[validate(each(exists(User::id, filter = User::deleted_at.is_null())))]
    pub corrector_ids: Vec<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct BulkIdsInput {
    #[validate(required, min_items(1))]
    pub ids: Vec<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ImportExcelInput {
    #[validate(required, extensions("xlsx", "xls"), max_kilobytes(10240))]
    pub file: UploadedFile,
}

pub async fn index(Query(filters): Query<SubjectFilters>) -> laravel::Result<Page> {
    let mut query = Subject::query()
        .filter(Subject::deleted_at.is_null())
        .with((Subject::religion, Subject::departments, Subject::correctors));

    if let Some(search) = filters.search.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        query = query.filter(Subject::code.contains(search) | Subject::name.contains(search));
    }

    let subjects = query
        .order_by(Subject::code.asc())
        .order_by(Subject::name.asc())
        .paginate(15)
        .await?
        .with_query_string();

    let religions = Religion::query().order_by(Religion::name.asc()).get().await?;
    let departments = Department::query()
        .filter(Department::deleted_at.is_null())
        .order_by(Department::name.asc())
        .get()
        .await?;
    let teachers = User::query()
        .filter(User::deleted_at.is_null())
        .filter(User::is_active.eq(true))
        .filter(User::role.eq(UserRole::Guru) | User::role.eq(UserRole::Admin))
        .order_by(User::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Master/Subjects",
        props! {
            subjects => subjects,
            religions => religions,
            departments => departments,
            teachers => teachers,
            filters => serde_json::json!({ "search": filters.search.unwrap_or_default() }),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<SaveSubject>,
) -> laravel::Result<Redirect> {
    let code = form.code.trim().to_owned();
    let exists = Subject::query()
        .filter(Subject::deleted_at.is_null())
        .filter(Subject::code.eq(&code))
        .exists()
        .await?;

    if exists {
        invalid!(code => "Kode mata pelajaran sudah digunakan.");
    }

    if let Some(rid) = form.religion_id
        && Religion::find(rid).await?.is_none()
    {
        invalid!(religion_id => "Agama yang dipilih tidak ditemukan.");
    }

    let subject = create!(Subject {
        code: &code,
        name: form.name.trim(),
        all_departments: form.all_departments,
        religion_id: form.religion_id,
    })
    .await?;

    if form.all_departments {
        subject.departments().sync(Vec::<Uuid>::new()).await?;
    } else {
        subject.departments().sync(&form.department_ids).await?;
    }
    subject.correctors().sync(&form.corrector_ids).await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "subject.create",
        "subjects",
        Some(subject.id.to_string()),
        Some(serde_json::json!({ "code": subject.code, "name": subject.name })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Mata pelajaran berhasil ditambahkan."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut subject: Subject,
    Valid(form): Valid<SaveSubject>,
) -> laravel::Result<Redirect> {
    let code = form.code.trim().to_owned();
    let conflict = Subject::query()
        .filter(Subject::deleted_at.is_null())
        .filter(Subject::code.eq(&code))
        .filter(Subject::id.ne(subject.id))
        .exists()
        .await?;

    if conflict {
        invalid!(code => "Kode mata pelajaran sudah digunakan oleh mapel lain.");
    }

    update!(subject {
        code: &code,
        name: form.name.trim(),
        all_departments: form.all_departments,
        religion_id: form.religion_id,
    })
    .await?;

    if form.all_departments {
        subject.departments().sync(Vec::<Uuid>::new()).await?;
    } else {
        subject.departments().sync(&form.department_ids).await?;
    }
    subject.correctors().sync(&form.corrector_ids).await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "subject.update",
        "subjects",
        Some(subject.id.to_string()),
        None,
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Mata pelajaran berhasil diperbarui."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut subject: Subject,
) -> laravel::Result<Redirect> {
    let id = subject.id.to_string();
    update!(subject {
        deleted_at: Some(laravel::now()),
        deleted_by: Some(user.id),
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "subject.delete",
        "subjects",
        Some(id),
        None,
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Mata pelajaran berhasil dihapus."))
}

pub async fn bulk_delete(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<BulkIdsInput>,
) -> laravel::Result<Redirect> {
    let count = form.ids.len();
    update!(Subject::query().filter(Subject::id.is_in(&form.ids)) {
        deleted_at: Some(laravel::now()),
        deleted_by: Some(user.id),
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "subject.bulk_delete",
        "subjects",
        None,
        Some(serde_json::json!({ "count": count })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("{count} mata pelajaran berhasil dihapus.")))
}

pub async fn import_excel(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ImportExcelInput>,
) -> laravel::Result<Redirect> {
    let bytes = form.file.bytes().await?;
    let rows = read_sheet_rows(&bytes)?;
    if rows.is_empty() {
        invalid!(file => "File Excel kosong atau tidak memiliki baris data setelah header.");
    }

    let religion_map: HashMap<String, Uuid> = Religion::all()
        .await?
        .into_iter()
        .map(|r| (r.code.to_ascii_uppercase(), r.id))
        .collect();

    let dept_map: HashMap<String, Uuid> = Department::query()
        .filter(Department::deleted_at.is_null())
        .get()
        .await?
        .into_iter()
        .map(|d| (d.code.to_ascii_uppercase(), d.id))
        .collect();

    let existing_codes: Vec<String> = Subject::query()
        .filter(Subject::deleted_at.is_null())
        .pluck(Subject::code)
        .await?;
    let mut seen_codes: std::collections::HashSet<String> = existing_codes
        .into_iter()
        .map(|c| c.to_ascii_uppercase())
        .collect();

    let mut imported = 0usize;
    let mut skipped = 0usize;

    db::transaction(async |_| {
        for row in &rows {
            let code = row.first().map(|s| s.trim().to_ascii_uppercase()).unwrap_or_default();
            let name = row.get(1).map(|s| s.trim()).unwrap_or_default();
            if code.is_empty() || name.is_empty() || seen_codes.contains(&code) {
                skipped += 1;
                continue;
            }

            let rel_cell = row.get(2).map(|s| s.trim()).unwrap_or_default();
            let religion_id = if rel_cell.is_empty() || rel_cell == "0" {
                None
            } else {
                religion_map.get(&rel_cell.to_ascii_uppercase()).copied()
            };

            let dept_cell = row.get(3).map(|s| s.trim()).unwrap_or_default();
            let dept_ids: Vec<Uuid> = if dept_cell.is_empty() || dept_cell == "0" || dept_cell == "[]" {
                Vec::new()
            } else {
                dept_cell
                    .split(',')
                    .filter_map(|token| dept_map.get(&token.trim().to_ascii_uppercase()).copied())
                    .collect()
            };

            let all_departments = dept_ids.is_empty();
            let subject = create!(Subject {
                code: &code,
                name,
                all_departments,
                religion_id,
            })
            .await?;

            if !dept_ids.is_empty() {
                subject.departments().sync(&dept_ids).await?;
            }

            seen_codes.insert(code);
            imported += 1;
        }
        Ok(())
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "subject.import",
        "subjects",
        None,
        Some(serde_json::json!({ "imported": imported, "skipped": skipped })),
        None,
    )
    .await?;

    Ok(Redirect::back().with(
        "status",
        format!("Import mata pelajaran selesai: {imported} ditambahkan, {skipped} dilewati."),
    ))
}
