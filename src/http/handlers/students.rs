use std::collections::{HashMap, HashSet};

use laravel::hash::Password;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use qrcode::QrCode;
use qrcode::render::svg;
use serde::Serialize;

use crate::models::{
    AuditLog, Department, Group, GroupMember, Religion, Student, StudentStatus, User,
};
use crate::services::excel::read_sheet_rows;

#[laravel::query]
pub struct StudentFilters {
    pub search: Option<String>,
    pub session_number: Option<i32>,
    pub department_id: Option<Uuid>,
    pub group_id: Option<Uuid>,
    pub status: Option<String>,
}

#[laravel::query]
pub struct CardFilters {
    pub session_number: Option<i32>,
    pub department_id: Option<Uuid>,
    pub group_id: Option<Uuid>,
    pub ids: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreStudentInput {
    #[validate(required, max_length(50), unique(Student::exam_number))]
    pub exam_number: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(min_value(1), max_value(10))]
    pub session_number: i32,
    #[validate(required, exists(Religion::id))]
    pub religion_id: Uuid,
    #[validate(required, exists(Department::id, filter = Department::deleted_at.is_null()))]
    pub department_id: Uuid,
    #[validate(required, min_length(4))]
    pub password: Password,
    #[serde(default)]
    pub antiblock: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateStudentInput {
    #[validate(required, max_length(50), unique(Student::exam_number, ignore = route("student")))]
    pub exam_number: String,
    #[validate(required, max_length(255))]
    pub name: String,
    #[validate(min_value(1), max_value(10))]
    pub session_number: i32,
    #[validate(required, exists(Religion::id))]
    pub religion_id: Uuid,
    #[validate(required, exists(Department::id, filter = Department::deleted_at.is_null()))]
    pub department_id: Uuid,
    #[validate(min_length(4))]
    pub password: Option<Password>,
    #[serde(default)]
    pub antiblock: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StudentIdsInput {
    #[validate(required, min_items(1))]
    pub ids: Vec<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SuspendStudentInput {
    #[validate(max_length(255))]
    pub block_reason: Option<String>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ImportStudentsInput {
    #[validate(required, extensions("xlsx", "xls"), max_kilobytes(10240))]
    pub file: UploadedFile,
}

#[derive(Serialize)]
struct StudentRowDto {
    id: Uuid,
    exam_number: String,
    name: String,
    session_number: i32,
    religion_id: Uuid,
    religion_name: String,
    department_id: Uuid,
    department_name: String,
    status: StudentStatus,
    block_reason: Option<String>,
    antiblock: bool,
    has_active_session: bool,
}

#[derive(Serialize)]
struct StudentCardDto {
    id: Uuid,
    exam_number: String,
    name: String,
    session_number: i32,
    department_name: String,
    group_name: String,
    card_password: String,
    qr_svg: String,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<StudentFilters>,
) -> laravel::Result<Page> {
    let mut query = Student::query()
        .filter(Student::deleted_at.is_null())
        .with((Student::religion, Student::department));

    if let Some(search) = filters.search.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        query = query.filter(Student::exam_number.contains(search) | Student::name.contains(search));
    }

    if let Some(sesi) = filters.session_number {
        query = query.filter(Student::session_number.eq(sesi));
    }

    if let Some(dept_id) = filters.department_id {
        query = query.filter(Student::department_id.eq(dept_id));
    }

    match filters.status.as_deref() {
        Some("active") => query = query.filter(Student::status.eq(StudentStatus::Active)),
        Some("suspended") => query = query.filter(Student::status.eq(StudentStatus::Suspended)),
        _ => {}
    }

    if let Some(group_id) = filters.group_id {
        let member_ids: Vec<Uuid> = GroupMember::query()
            .filter(GroupMember::group_id.eq(group_id))
            .filter(GroupMember::deleted_at.is_null())
            .pluck(GroupMember::student_id)
            .await?;

        query = query.filter(Student::id.is_in(member_ids));
    }

    let students = query
        .order_by(Student::session_number.asc())
        .order_by(Student::exam_number.asc())
        .paginate(20)
        .await?
        .with_query_string()
        .map(|s| StudentRowDto {
            id: s.id,
            exam_number: s.exam_number.clone(),
            name: s.name.clone(),
            session_number: s.session_number,
            religion_id: s.religion_id,
            religion_name: s.religion.name.clone(),
            department_id: s.department_id,
            department_name: s.department.name.clone(),
            status: s.status,
            block_reason: s.block_reason.clone(),
            antiblock: s.antiblock,
            has_active_session: s.session_token_hash.is_some(),
        });

    let religions = Religion::query().order_by(Religion::name.asc()).get().await?;
    let departments = Department::query()
        .filter(Department::deleted_at.is_null())
        .order_by(Department::name.asc())
        .get()
        .await?;
    let groups = Group::query()
        .filter(Group::deleted_at.is_null())
        .order_by(Group::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Master/Students",
        props! {
            students => students,
            religions => religions,
            departments => departments,
            groups => groups,
            canManage => user.role.is_admin(),
            filters => serde_json::json!({
                "search": filters.search.unwrap_or_default(),
                "session_number": filters.session_number,
                "department_id": filters.department_id,
                "group_id": filters.group_id,
                "status": filters.status.unwrap_or_default(),
            }),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreStudentInput>,
) -> laravel::Result<Redirect> {
    let raw_pw = form.password.as_str().to_owned();
    let student = create!(Student {
        exam_number: form.exam_number.trim(),
        name: form.name.trim(),
        session_number: form.session_number,
        religion_id: form.religion_id,
        department_id: form.department_id,
        password_hash: &form.password,
        card_password_encrypted: Some(raw_pw),
        status: StudentStatus::Active,
        antiblock: form.antiblock,
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "student.create",
        "students",
        Some(student.id.to_string()),
        Some(serde_json::json!({ "exam_number": student.exam_number })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Data peserta berhasil ditambahkan."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut student: Student,
    Valid(form): Valid<UpdateStudentInput>,
) -> laravel::Result<Redirect> {
    update!(student {
        exam_number: form.exam_number.trim(),
        name: form.name.trim(),
        session_number: form.session_number,
        religion_id: form.religion_id,
        department_id: form.department_id,
        antiblock: form.antiblock,
    })
    .await?;

    if let Some(new_pw) = form.password.as_ref() {
        let raw_pw = new_pw.as_str().to_owned();
        update!(student {
            password_hash: new_pw,
            card_password_encrypted: Some(raw_pw),
        })
        .await?;
    }

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "student.update",
        "students",
        Some(student.id.to_string()),
        None,
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Data peserta berhasil diperbarui."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut student: Student,
) -> laravel::Result<Redirect> {
    let id = student.id.to_string();
    update!(student {
        session_token_hash: None::<String>,
        deleted_at: Some(laravel::now()),
        deleted_by: Some(user.id),
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "student.delete",
        "students",
        Some(id),
        None,
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Peserta berhasil dihapus."))
}

pub async fn bulk_delete(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StudentIdsInput>,
) -> laravel::Result<Redirect> {
    let count = form.ids.len();
    update!(Student::query().filter(Student::id.is_in(&form.ids)) {
        session_token_hash: None::<String>,
        deleted_at: Some(laravel::now()),
        deleted_by: Some(user.id),
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "student.bulk_delete",
        "students",
        None,
        Some(serde_json::json!({ "count": count })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("{count} peserta berhasil dihapus.")))
}

pub async fn import_excel(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<ImportStudentsInput>,
) -> laravel::Result<Redirect> {
    let bytes = form.file.bytes().await?;
    let rows = read_sheet_rows(&bytes)?;
    if rows.is_empty() {
        invalid!(file => "File Excel kosong atau tidak memiliki baris data.");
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

    let existing_numbers: Vec<String> = Student::query().pluck(Student::exam_number).await?;
    let mut seen: HashSet<String> = existing_numbers.into_iter().collect();

    let mut imported = 0usize;
    let mut skipped = 0usize;

    for row in &rows {
        let session_number: i32 = row.first().and_then(|s| s.parse().ok()).unwrap_or(1).max(1);
        let exam_number = row.get(1).map(|s| s.trim()).unwrap_or_default();
        let name = row.get(2).map(|s| s.trim()).unwrap_or_default();
        let password = row.get(3).map(|s| s.trim()).unwrap_or_default();
        let dept_code = row
            .get(4)
            .map(|s| s.trim().to_ascii_uppercase())
            .unwrap_or_default();
        let rel_code = row
            .get(5)
            .map(|s| s.trim().to_ascii_uppercase())
            .unwrap_or_default();

        if exam_number.is_empty()
            || name.is_empty()
            || password.len() < 4
            || seen.contains(exam_number)
        {
            skipped += 1;
            continue;
        }

        let (Some(&department_id), Some(&religion_id)) =
            (dept_map.get(&dept_code), religion_map.get(&rel_code))
        else {
            skipped += 1;
            continue;
        };

        create!(Student {
            exam_number,
            name,
            session_number,
            religion_id,
            department_id,
            password_hash: password,
            card_password_encrypted: Some(password.to_owned()),
            status: StudentStatus::Active,
            antiblock: false,
        })
        .await?;

        seen.insert(exam_number.to_owned());
        imported += 1;
    }

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "student.import",
        "students",
        None,
        Some(serde_json::json!({ "imported": imported, "skipped": skipped })),
        None,
    )
    .await?;

    Ok(Redirect::back().with(
        "status",
        format!("Import peserta selesai: {imported} ditambahkan, {skipped} dilewati."),
    ))
}

pub async fn unblock(
    Authenticated(user): Authenticated<User>,
    mut student: Student,
) -> laravel::Result<Redirect> {
    update!(student {
        status: StudentStatus::Active,
        block_reason: None::<String>,
        session_token_hash: None::<String>,
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "student.unblock",
        "students",
        Some(student.id.to_string()),
        Some(serde_json::json!({ "exam_number": student.exam_number })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Blokir {} dibuka & sesi login direset.", student.name)))
}

pub async fn suspend(
    Authenticated(user): Authenticated<User>,
    mut student: Student,
    Valid(form): Valid<SuspendStudentInput>,
) -> laravel::Result<Redirect> {
    let reason = form
        .block_reason
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| "Diblokir oleh staf".to_owned());

    update!(student {
        status: StudentStatus::Suspended,
        block_reason: Some(reason.clone()),
        session_token_hash: None::<String>,
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "student.suspend",
        "students",
        Some(student.id.to_string()),
        Some(serde_json::json!({ "reason": reason })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Peserta {} berhasil diblokir.", student.name)))
}

pub async fn toggle_antiblock(
    Authenticated(user): Authenticated<User>,
    mut student: Student,
) -> laravel::Result<Redirect> {
    let next_state = !student.antiblock;
    update!(student {
        antiblock: next_state,
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "student.toggle_antiblock",
        "students",
        Some(student.id.to_string()),
        Some(serde_json::json!({ "antiblock": next_state })),
        None,
    )
    .await?;

    Ok(Redirect::back().with(
        "status",
        if next_state {
            "Mode Antiblock diaktifkan untuk peserta tersebut."
        } else {
            "Mode Antiblock dinonaktifkan."
        },
    ))
}

pub async fn reset_login(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StudentIdsInput>,
) -> laravel::Result<Redirect> {
    let count = form.ids.len();
    update!(Student::query().filter(Student::id.is_in(&form.ids)) {
        session_token_hash: None::<String>,
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "student.reset_login",
        "students",
        None,
        Some(serde_json::json!({ "count": count })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Sesi login {count} peserta berhasil direset.")))
}

pub async fn cards(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<CardFilters>,
) -> laravel::Result<Page> {
    let mut query = Student::query()
        .filter(Student::deleted_at.is_null())
        .with(Student::department);

    if let Some(ids_raw) = filters.ids.as_deref().filter(|s| !s.trim().is_empty()) {
        let parsed_ids: Vec<Uuid> = ids_raw
            .split(',')
            .filter_map(|token| token.trim().parse::<Uuid>().ok())
            .collect();
        if !parsed_ids.is_empty() {
            query = query.filter(Student::id.is_in(parsed_ids));
        }
    }

    if let Some(sesi) = filters.session_number {
        query = query.filter(Student::session_number.eq(sesi));
    }

    if let Some(dept_id) = filters.department_id {
        query = query.filter(Student::department_id.eq(dept_id));
    }

    if let Some(group_id) = filters.group_id {
        let member_ids: Vec<Uuid> = GroupMember::query()
            .filter(GroupMember::group_id.eq(group_id))
            .filter(GroupMember::deleted_at.is_null())
            .pluck(GroupMember::student_id)
            .await?;
        query = query.filter(Student::id.is_in(member_ids));
    }

    let students = query
        .order_by(Student::session_number.asc())
        .order_by(Student::exam_number.asc())
        .limit(200)
        .get()
        .await?;

    let memberships = GroupMember::query()
        .filter(GroupMember::deleted_at.is_null())
        .with(GroupMember::group)
        .get()
        .await?;

    let mut group_names_by_student: HashMap<Uuid, String> = HashMap::new();
    for m in memberships {
        let g = &*m.group;
        if g.deleted_at.is_none() {
            group_names_by_student
                .entry(m.student_id)
                .or_insert_with(|| g.name.clone());
        }
    }

    let cards: Vec<StudentCardDto> = students
        .iter()
        .map(|s| {
            let qr_svg = QrCode::new(s.exam_number.as_bytes())
                .ok()
                .map(|code| {
                    code.render::<svg::Color>()
                        .min_dimensions(84, 84)
                        .max_dimensions(84, 84)
                        .dark_color(svg::Color("#182019"))
                        .light_color(svg::Color("#FFFFFF"))
                        .build()
                })
                .unwrap_or_default();

            StudentCardDto {
                id: s.id,
                exam_number: s.exam_number.clone(),
                name: s.name.clone(),
                session_number: s.session_number,
                department_name: s.department.name.clone(),
                group_name: group_names_by_student
                    .get(&s.id)
                    .cloned()
                    .unwrap_or_else(|| "-".to_owned()),
                card_password: s
                    .card_password_encrypted
                    .as_deref()
                    .map_or("------", String::as_str)
                    .to_owned(),
                qr_svg,
            }
        })
        .collect();

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "students.cards.view",
        "students",
        None,
        Some(serde_json::json!({ "card_count": cards.len() })),
        None,
    )
    .await?;

    let departments = Department::query()
        .filter(Department::deleted_at.is_null())
        .order_by(Department::name.asc())
        .get()
        .await?;
    let groups = Group::query()
        .filter(Group::deleted_at.is_null())
        .order_by(Group::name.asc())
        .get()
        .await?;

    Ok(inertia::render(
        "Master/StudentCards",
        props! {
            cards => cards,
            departments => departments,
            groups => groups,
            filters => serde_json::json!({
                "session_number": filters.session_number,
                "department_id": filters.department_id,
                "group_id": filters.group_id,
            }),
        },
    ))
}
