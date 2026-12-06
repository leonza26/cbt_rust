use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::invalid;

use crate::models::{AuditLog, Department, Religion, Student, Subject, User};

#[laravel::input]
#[validate(authenticated)]
pub struct StoreReligion {
    #[transform(uppercase)]
    #[validate(required, max_length(50), unique(Religion::code))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateReligion {
    #[transform(uppercase)]
    #[validate(required, max_length(50), unique(Religion::code, ignore = route("religion")))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreDepartment {
    #[transform(uppercase)]
    #[validate(required, max_length(50), unique(Department::code))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateDepartment {
    #[transform(uppercase)]
    #[validate(required, max_length(50), unique(Department::code, ignore = route("department")))]
    pub code: String,
    #[validate(required, max_length(255))]
    pub name: String,
}

pub async fn index() -> laravel::Result<Page> {
    let religions = Religion::query().order_by(Religion::name.asc()).get().await?;
    let departments = Department::query()
        .filter(Department::deleted_at.is_null())
        .order_by(Department::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Master/References",
        props! {
            religions => religions,
            departments => departments,
        },
    ))
}

pub async fn store_religion(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreReligion>,
) -> laravel::Result<Redirect> {
    let created = create!(Religion {
        code: form.code.trim(),
        name: form.name.trim(),
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "religion.create",
        "religions",
        Some(created.id.to_string()),
        Some(serde_json::json!({ "code": created.code, "name": created.name })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Data agama berhasil ditambahkan."))
}

pub async fn update_religion(
    Authenticated(user): Authenticated<User>,
    mut religion: Religion,
    Valid(form): Valid<UpdateReligion>,
) -> laravel::Result<Redirect> {
    update!(religion {
        code: form.code.trim(),
        name: form.name.trim(),
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "religion.update",
        "religions",
        Some(religion.id.to_string()),
        None,
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Data agama berhasil diperbarui."))
}

pub async fn destroy_religion(
    Authenticated(user): Authenticated<User>,
    religion: Religion,
) -> laravel::Result<Redirect> {
    let used_by_students = Student::query()
        .filter(Student::religion_id.eq(religion.id))
        .filter(Student::deleted_at.is_null())
        .exists()
        .await?;

    let used_by_subjects = Subject::query()
        .filter(Subject::religion_id.eq(religion.id))
        .filter(Subject::deleted_at.is_null())
        .exists()
        .await?;

    if used_by_students || used_by_subjects {
        invalid!(religion => "Agama tidak dapat dihapus karena masih dipakai oleh peserta atau mata pelajaran.");
    }

    let id = religion.id.to_string();
    religion.delete().await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "religion.delete",
        "religions",
        Some(id),
        None,
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Data agama berhasil dihapus."))
}

pub async fn store_department(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreDepartment>,
) -> laravel::Result<Redirect> {
    let created = create!(Department {
        code: form.code.trim(),
        name: form.name.trim(),
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "department.create",
        "departments",
        Some(created.id.to_string()),
        Some(serde_json::json!({ "code": created.code, "name": created.name })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Data jurusan berhasil ditambahkan."))
}

pub async fn update_department(
    Authenticated(user): Authenticated<User>,
    mut department: Department,
    Valid(form): Valid<UpdateDepartment>,
) -> laravel::Result<Redirect> {
    update!(department {
        code: form.code.trim(),
        name: form.name.trim(),
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "department.update",
        "departments",
        Some(department.id.to_string()),
        None,
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Data jurusan berhasil diperbarui."))
}

pub async fn destroy_department(
    Authenticated(user): Authenticated<User>,
    mut department: Department,
) -> laravel::Result<Redirect> {
    let used_by_students = Student::query()
        .filter(Student::department_id.eq(department.id))
        .filter(Student::deleted_at.is_null())
        .exists()
        .await?;

    if used_by_students {
        invalid!(department => "Jurusan masih digunakan oleh data peserta aktif.");
    }

    let id = department.id.to_string();
    update!(department {
        deleted_at: Some(laravel::now()),
        deleted_by: Some(user.id),
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "department.delete",
        "departments",
        Some(id),
        None,
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Data jurusan berhasil dihapus."))
}
