use std::collections::HashMap;

use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{AuditLog, Group, GroupMember, Student, User};
use crate::services::excel::read_sheet_rows;

#[laravel::query]
pub struct GroupQuery {
    pub group: Option<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveGroup {
    #[validate(required, max_length(255))]
    pub name: String,
    pub parent_id: Option<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct AddGroupMembersInput {
    #[validate(required, min_items(1))]
    pub student_ids: Vec<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ImportGroupMembersInput {
    #[validate(required, extensions("xlsx", "xls"), max_kilobytes(10240))]
    pub file: UploadedFile,
}

#[derive(Serialize)]
struct GroupSummaryDto {
    id: Uuid,
    parent_id: Option<Uuid>,
    name: String,
    member_count: usize,
}

#[derive(Serialize)]
struct MemberDto {
    id: Uuid,
    student_id: Uuid,
    exam_number: String,
    name: String,
    session_number: i32,
}

#[derive(Serialize)]
struct StudentPickerDto {
    id: Uuid,
    exam_number: String,
    name: String,
    session_number: i32,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<GroupQuery>,
) -> laravel::Result<Page> {
    let groups = Group::query()
        .filter(Group::deleted_at.is_null())
        .order_by(Group::name.asc())
        .get()
        .await?;

    let all_members = GroupMember::query()
        .filter(GroupMember::deleted_at.is_null())
        .get()
        .await?;

    let mut counts: HashMap<Uuid, usize> = HashMap::new();
    for m in &all_members {
        *counts.entry(m.group_id).or_default() += 1;
    }

    let group_dtos: Vec<GroupSummaryDto> = groups
        .iter()
        .map(|g| GroupSummaryDto {
            id: g.id,
            parent_id: g.parent_id,
            name: g.name.clone(),
            member_count: counts.get(&g.id).copied().unwrap_or(0),
        })
        .collect();

    let selected_id = query
        .group
        .filter(|id| groups.iter().any(|g| g.id == *id))
        .or_else(|| groups.first().map(|g| g.id));

    let members: Vec<MemberDto> = if let Some(group_id) = selected_id {
        let rows = GroupMember::query()
            .filter(GroupMember::group_id.eq(group_id))
            .filter(GroupMember::deleted_at.is_null())
            .with(GroupMember::student)
            .get()
            .await?;

        rows.into_iter()
            .filter_map(|row| {
                let s = &*row.student;
                if s.deleted_at.is_some() {
                    return None;
                }
                Some(MemberDto {
                    id: row.id,
                    student_id: s.id,
                    exam_number: s.exam_number.clone(),
                    name: s.name.clone(),
                    session_number: s.session_number,
                })
            })
            .collect()
    } else {
        Vec::new()
    };

    let member_student_ids: std::collections::HashSet<Uuid> =
        members.iter().map(|m| m.student_id).collect();

    let available_students: Vec<StudentPickerDto> = Student::query()
        .filter(Student::deleted_at.is_null())
        .order_by(Student::exam_number.asc())
        .get()
        .await?
        .into_iter()
        .filter(|s| !member_student_ids.contains(&s.id))
        .map(|s| StudentPickerDto {
            id: s.id,
            exam_number: s.exam_number,
            name: s.name,
            session_number: s.session_number,
        })
        .collect();

    Ok(inertia::render(
        "Master/Groups",
        props! {
            groups => group_dtos,
            selectedGroupId => selected_id,
            members => members,
            availableStudents => available_students,
            canManage => user.role.is_admin(),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<SaveGroup>,
) -> laravel::Result<Redirect> {
    if let Some(pid) = form.parent_id
        && Group::query()
            .filter(Group::id.eq(pid))
            .filter(Group::deleted_at.is_null())
            .first()
            .await?
            .is_none()
    {
        invalid!(parent_id => "Grup induk tidak ditemukan.");
    }

    let created = create!(Group {
        name: form.name.trim(),
        parent_id: form.parent_id,
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "group.create",
        "groups",
        Some(created.id.to_string()),
        Some(serde_json::json!({ "name": created.name })),
        None,
    )
    .await?;

    Ok(Redirect::to(format!("/groups?group={}", created.id))
        .with("status", "Kelas / grup berhasil dibuat."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut group: Group,
    Valid(form): Valid<SaveGroup>,
) -> laravel::Result<Redirect> {
    if form.parent_id == Some(group.id) {
        invalid!(parent_id => "Grup tidak dapat menjadi induk dirinya sendiri.");
    }

    update!(group {
        name: form.name.trim(),
        parent_id: form.parent_id,
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "group.update",
        "groups",
        Some(group.id.to_string()),
        None,
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Data kelas / grup berhasil diperbarui."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut group: Group,
) -> laravel::Result<Redirect> {
    let now = laravel::now();
    let group_id = group.id;

    update!(Group::query().filter(Group::parent_id.eq(group_id)) {
        parent_id: None::<Uuid>,
    })
    .await?;

    update!(GroupMember::query().filter(GroupMember::group_id.eq(group_id)) {
        deleted_at: Some(now.clone()),
        deleted_by: Some(user.id),
    })
    .await?;

    update!(group {
        deleted_at: Some(now),
        deleted_by: Some(user.id),
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "group.delete",
        "groups",
        Some(group_id.to_string()),
        None,
        None,
    )
    .await?;

    Ok(Redirect::to("/groups").with("status", "Kelas / grup berhasil dihapus."))
}

pub async fn add_members(
    Authenticated(user): Authenticated<User>,
    group: Group,
    Valid(form): Valid<AddGroupMembersInput>,
) -> laravel::Result<Redirect> {
    let added = upsert_group_members(group.id, &form.student_ids).await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "group.members.add",
        "groups",
        Some(group.id.to_string()),
        Some(serde_json::json!({ "added": added })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("{added} peserta ditambahkan ke grup.")))
}

pub async fn remove_member(
    Authenticated(user): Authenticated<User>,
    Params((group_id, student_id)): Params<(Uuid, Uuid)>,
) -> laravel::Result<Redirect> {
    let Some(mut member) = GroupMember::query()
        .filter(GroupMember::group_id.eq(group_id))
        .filter(GroupMember::student_id.eq(student_id))
        .filter(GroupMember::deleted_at.is_null())
        .first()
        .await?
    else {
        laravel::abort!(404);
    };

    update!(member {
        deleted_at: Some(laravel::now()),
        deleted_by: Some(user.id),
    })
    .await?;

    Ok(Redirect::back().with("status", "Anggota berhasil dikeluarkan dari grup."))
}

pub async fn import_members(
    Authenticated(user): Authenticated<User>,
    group: Group,
    Valid(form): Valid<ImportGroupMembersInput>,
) -> laravel::Result<Redirect> {
    let bytes = form.file.bytes().await?;
    let rows = read_sheet_rows(&bytes)?;
    if rows.is_empty() {
        invalid!(file => "File Excel kosong.");
    }

    let exam_numbers: Vec<String> = rows
        .iter()
        .filter_map(|row| {
            let candidate = row
                .get(1)
                .map(|s| s.trim())
                .filter(|s| !s.is_empty())
                .or_else(|| row.first().map(|s| s.trim()).filter(|s| !s.is_empty()));
            candidate.map(str::to_owned)
        })
        .collect();

    if exam_numbers.is_empty() {
        invalid!(file => "Tidak ditemukan kolom nomor ujian pada file Excel.");
    }

    let student_ids: Vec<Uuid> = Student::query()
        .filter(Student::deleted_at.is_null())
        .filter(Student::exam_number.is_in(&exam_numbers))
        .pluck(Student::id)
        .await?;

    let added = upsert_group_members(group.id, &student_ids).await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "group.members.import",
        "groups",
        Some(group.id.to_string()),
        Some(serde_json::json!({ "added": added, "matched": student_ids.len() })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Import anggota grup selesai: {added} peserta dimasukkan.")))
}

async fn upsert_group_members(group_id: Uuid, student_ids: &[Uuid]) -> laravel::Result<usize> {
    let mut count = 0usize;

    for &student_id in student_ids {
        if Student::query()
            .filter(Student::id.eq(student_id))
            .filter(Student::deleted_at.is_null())
            .first()
            .await?
            .is_none()
        {
            continue;
        }

        if let Some(mut existing) = GroupMember::query()
            .filter(GroupMember::group_id.eq(group_id))
            .filter(GroupMember::student_id.eq(student_id))
            .first()
            .await?
        {
            if existing.deleted_at.is_some() {
                update!(existing {
                    deleted_at: None::<Timestamp>,
                    deleted_by: None::<Uuid>,
                })
                .await?;
                count += 1;
            }
        } else {
            create!(GroupMember {
                group_id,
                student_id,
            })
            .await?;
            count += 1;
        }
    }

    Ok(count)
}
