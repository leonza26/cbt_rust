use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read, Write};

use laravel::crypt;
use laravel::db;
use laravel::model::create;
use laravel::storage;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::models::{SystemBackup, User};

const BACKUP_FORMAT_VERSION: u32 = 1;
const BACKUP_DISK: &str = "backups";
const MAX_RESTORE_ARCHIVE_BYTES: u64 = 64 * 1024 * 1024;
const MAX_MANIFEST_BYTES: u64 = 2 * 1024 * 1024;
const MAX_PAYLOAD_BYTES: u64 = 64 * 1024 * 1024;

#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
struct BackupSchoolProfileRow {
    id: Uuid,
    school_name: String,
    education_level: String,
    npsn_nsm: Option<String>,
    address: Option<String>,
    phone: Option<String>,
    email: Option<String>,
    headmaster_name: Option<String>,
    headmaster_nip: Option<String>,
    logo_path: Option<String>,
    letterhead_line_1: Option<String>,
    letterhead_line_2: Option<String>,
    active_academic_year: String,
    is_active: bool,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
struct BackupSettingRow {
    id: Uuid,
    #[db(rename = "key")]
    key_name: String,
    group_name: String,
    value: Value,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
struct BackupReligionRow {
    id: Uuid,
    code: String,
    name: String,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
struct BackupDepartmentRow {
    id: Uuid,
    code: String,
    name: String,
    deleted_by: Option<Uuid>,
    deleted_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
struct BackupSubjectRow {
    id: Uuid,
    code: String,
    name: String,
    all_departments: bool,
    religion_id: Option<Uuid>,
    deleted_by: Option<Uuid>,
    deleted_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
struct BackupSubjectDeptRow {
    subject_id: Uuid,
    department_id: Uuid,
}

#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
struct BackupSubjectCorrectorRow {
    subject_id: Uuid,
    user_id: Uuid,
}

#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
struct BackupGroupRow {
    id: Uuid,
    parent_id: Option<Uuid>,
    name: String,
    deleted_by: Option<Uuid>,
    deleted_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
struct BackupStudentRow {
    id: Uuid,
    exam_number: String,
    name: String,
    session_number: i32,
    religion_id: Uuid,
    department_id: Uuid,
    password_hash: String,
    card_password_encrypted: Option<String>,
    status: String,
    block_reason: Option<String>,
    antiblock: bool,
    deleted_by: Option<Uuid>,
    deleted_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
struct BackupGroupMemberRow {
    id: Uuid,
    group_id: Uuid,
    student_id: Uuid,
    deleted_by: Option<Uuid>,
    deleted_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
struct BackupMediaDirectoryRow {
    id: Uuid,
    name: String,
    slug: String,
    created_by: Option<Uuid>,
    deleted_by: Option<Uuid>,
    deleted_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
struct BackupMediaFileRow {
    id: Uuid,
    directory_id: Uuid,
    filename: String,
    relative_path: String,
    mime_type: String,
    extension: String,
    size_bytes: i64,
    deleted_by: Option<Uuid>,
    deleted_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
struct BackupQuestionBankRow {
    id: Uuid,
    code: String,
    subject_id: Uuid,
    author_id: Uuid,
    directory_id: Uuid,
    quota_pg: i32,
    option_count_pg: i8,
    quota_listening: i32,
    option_count_listening: i8,
    quota_essay: i32,
    quota_pg_complex: i32,
    quota_short_answer: i32,
    quota_matching: i32,
    quota_ordering: i32,
    quota_true_false: i32,
    quota_agree_disagree: i32,
    weights_json: Value,
    is_locked: bool,
    lock_key: Option<String>,
    locked_by: Option<Uuid>,
    deleted_by: Option<Uuid>,
    deleted_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
struct BackupAdaptiveBankRow {
    id: Uuid,
    subject_id: Uuid,
    code: String,
    name: String,
    max_pg: i32,
    deleted_by: Option<Uuid>,
    deleted_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
struct BackupQuestionRow {
    id: Uuid,
    question_bank_id: Uuid,
    question_type: i8,
    layout: i8,
    case_sensitive: bool,
    is_rtl: bool,
    prompt_html: String,
    reference_html: Option<String>,
    audio_path: Option<String>,
    max_audio_plays: i8,
    direction: Option<String>,
    analysis_json: Option<String>,
    deleted_by: Option<Uuid>,
    deleted_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize, db::FromRow)]
struct BackupQuestionOptionRow {
    id: Uuid,
    question_id: Uuid,
    sort_order: i32,
    option_html: String,
    is_correct: bool,
    meta_json: Option<Value>,
    deleted_by: Option<Uuid>,
    deleted_at: Option<Timestamp>,
    created_at: Timestamp,
    updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct BackupPayload {
    version: u32,
    app_version: String,
    created_at: String,
    school_profiles: Vec<BackupSchoolProfileRow>,
    settings: Vec<BackupSettingRow>,
    religions: Vec<BackupReligionRow>,
    departments: Vec<BackupDepartmentRow>,
    subjects: Vec<BackupSubjectRow>,
    subject_departments: Vec<BackupSubjectDeptRow>,
    subject_correctors: Vec<BackupSubjectCorrectorRow>,
    groups: Vec<BackupGroupRow>,
    students: Vec<BackupStudentRow>,
    group_members: Vec<BackupGroupMemberRow>,
    media_directories: Vec<BackupMediaDirectoryRow>,
    media_files: Vec<BackupMediaFileRow>,
    question_banks: Vec<BackupQuestionBankRow>,
    adaptive_question_banks: Vec<BackupAdaptiveBankRow>,
    questions: Vec<BackupQuestionRow>,
    question_options: Vec<BackupQuestionOptionRow>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
struct BackupManifest {
    version: u32,
    app_version: String,
    created_at: String,
    sha256: String,
    counts: HashMap<String, usize>,
}

fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    hex::encode(hasher.finalize())
}

pub async fn create_backup(actor_id: Option<Uuid>) -> laravel::Result<SystemBackup> {
    let school_profiles = db::query!(
        "SELECT id, school_name, education_level, npsn_nsm, address, phone, email, headmaster_name, headmaster_nip, logo_path, letterhead_line_1, letterhead_line_2, active_academic_year, is_active, created_at, updated_at FROM school_profiles"
    )
    .select_as::<BackupSchoolProfileRow>()
    .await?;

    let settings = db::query!(
        "SELECT id, `key`, group_name, value, created_at, updated_at FROM settings"
    )
    .select_as::<BackupSettingRow>()
    .await?;

    let religions = db::query!("SELECT id, code, name, created_at, updated_at FROM religions")
        .select_as::<BackupReligionRow>()
        .await?;

    let departments = db::query!(
        "SELECT id, code, name, deleted_by, deleted_at, created_at, updated_at FROM departments"
    )
    .select_as::<BackupDepartmentRow>()
    .await?;

    let subjects = db::query!(
        "SELECT id, code, name, all_departments, religion_id, deleted_by, deleted_at, created_at, updated_at FROM subjects"
    )
    .select_as::<BackupSubjectRow>()
    .await?;

    let subject_departments = db::query!("SELECT subject_id, department_id FROM subject_departments")
        .select_as::<BackupSubjectDeptRow>()
        .await?;

    let subject_correctors = db::query!("SELECT subject_id, user_id FROM subject_correctors")
        .select_as::<BackupSubjectCorrectorRow>()
        .await?;

    let groups = db::query!(
        "SELECT id, parent_id, name, deleted_by, deleted_at, created_at, updated_at FROM `groups`"
    )
    .select_as::<BackupGroupRow>()
    .await?;

    let students = db::query!(
        "SELECT id, exam_number, name, session_number, religion_id, department_id, password_hash, card_password_encrypted, CAST(status AS CHAR) AS status, block_reason, antiblock, deleted_by, deleted_at, created_at, updated_at FROM students"
    )
    .select_as::<BackupStudentRow>()
    .await?;

    let group_members = db::query!(
        "SELECT id, group_id, student_id, deleted_by, deleted_at, created_at, updated_at FROM group_members"
    )
    .select_as::<BackupGroupMemberRow>()
    .await?;

    let media_directories = db::query!(
        "SELECT id, name, slug, created_by, deleted_by, deleted_at, created_at, updated_at FROM media_directories"
    )
    .select_as::<BackupMediaDirectoryRow>()
    .await?;

    let media_files = db::query!(
        "SELECT id, directory_id, filename, relative_path, mime_type, extension, size_bytes, deleted_by, deleted_at, created_at, updated_at FROM media_files"
    )
    .select_as::<BackupMediaFileRow>()
    .await?;

    let question_banks = db::query!(
        "SELECT id, code, subject_id, author_id, directory_id, quota_pg, option_count_pg, quota_listening, option_count_listening, quota_essay, quota_pg_complex, quota_short_answer, quota_matching, quota_ordering, quota_true_false, quota_agree_disagree, weights_json, is_locked, lock_key, locked_by, deleted_by, deleted_at, created_at, updated_at FROM question_banks"
    )
    .select_as::<BackupQuestionBankRow>()
    .await?;

    let adaptive_question_banks = db::query!(
        "SELECT id, subject_id, code, name, max_pg, deleted_by, deleted_at, created_at, updated_at FROM adaptive_question_banks"
    )
    .select_as::<BackupAdaptiveBankRow>()
    .await?;

    let questions = db::query!(
        "SELECT id, question_bank_id, question_type, layout, case_sensitive, is_rtl, prompt_html, reference_html, audio_path, max_audio_plays, direction, analysis_json, deleted_by, deleted_at, created_at, updated_at FROM questions"
    )
    .select_as::<BackupQuestionRow>()
    .await?;

    let question_options = db::query!(
        "SELECT id, question_id, sort_order, option_html, is_correct, meta_json, deleted_by, deleted_at, created_at, updated_at FROM question_options"
    )
    .select_as::<BackupQuestionOptionRow>()
    .await?;

    let now = laravel::now();
    let app_version = env!("CARGO_PKG_VERSION").to_owned();
    let created_at = now.to_string();

    let mut counts = HashMap::new();
    counts.insert("school_profiles".to_owned(), school_profiles.len());
    counts.insert("settings".to_owned(), settings.len());
    counts.insert("religions".to_owned(), religions.len());
    counts.insert("departments".to_owned(), departments.len());
    counts.insert("subjects".to_owned(), subjects.len());
    counts.insert("groups".to_owned(), groups.len());
    counts.insert("students".to_owned(), students.len());
    counts.insert("media_directories".to_owned(), media_directories.len());
    counts.insert("media_files".to_owned(), media_files.len());
    counts.insert("question_banks".to_owned(), question_banks.len());
    counts.insert("adaptive_question_banks".to_owned(), adaptive_question_banks.len());
    counts.insert("questions".to_owned(), questions.len());
    counts.insert("question_options".to_owned(), question_options.len());

    let payload = BackupPayload {
        version: BACKUP_FORMAT_VERSION,
        app_version: app_version.clone(),
        created_at: created_at.clone(),
        school_profiles,
        settings,
        religions,
        departments,
        subjects,
        subject_departments,
        subject_correctors,
        groups,
        students,
        group_members,
        media_directories,
        media_files,
        question_banks,
        adaptive_question_banks,
        questions,
        question_options,
    };

    let plaintext = serde_json::to_string(&payload)?;
    let checksum = sha256_hex(plaintext.as_bytes());
    let encrypted_payload = crypt::encrypt_string(&plaintext)?;

    let manifest = BackupManifest {
        version: BACKUP_FORMAT_VERSION,
        app_version: app_version.clone(),
        created_at,
        sha256: checksum,
        counts: counts.clone(),
    };
    let manifest_json = serde_json::to_string_pretty(&manifest)?;

    let mut buf = Cursor::new(Vec::new());
    {
        let mut zip = ZipWriter::new(&mut buf);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        zip.start_file("manifest.json", opts)
            .map_err(|err| laravel::Error::msg(format!("Gagal menulis manifest ZIP: {err}")))?;
        zip.write_all(manifest_json.as_bytes())
            .map_err(|err| laravel::Error::msg(format!("Gagal menulis isi manifest: {err}")))?;

        zip.start_file("payload.enc", opts)
            .map_err(|err| laravel::Error::msg(format!("Gagal menulis payload ZIP: {err}")))?;
        zip.write_all(encrypted_payload.as_bytes())
            .map_err(|err| laravel::Error::msg(format!("Gagal menulis payload terenkripsi: {err}")))?;
        zip.finish()
            .map_err(|err| laravel::Error::msg(format!("Gagal menyelesaikan arsip backup: {err}")))?;
    }

    let archive_bytes = buf.into_inner();
    let stamp = now.strftime("%Y%m%d-%H%M%S").to_string();
    let suffix = laravel::str::random(6).to_ascii_lowercase();
    let filename = format!("diniyahcbt-{stamp}-{suffix}.diniyahbak");

    storage::disk(BACKUP_DISK)?
        .put(&filename, archive_bytes.clone())
        .await?;

    let detail = serde_json::json!({
        "size_bytes": archive_bytes.len(),
        "sha256": manifest.sha256,
        "counts": counts,
    });

    create!(SystemBackup {
        filename,
        app_version,
        backup_type: "BACKUP",
        status: "SUCCESS",
        detail: Some(detail),
        created_by: actor_id,
    })
    .await
}

pub async fn read_backup_bytes(backup: &SystemBackup) -> laravel::Result<Vec<u8>> {
    let bytes = storage::disk(BACKUP_DISK)?
        .get_with_limit(&backup.filename, MAX_RESTORE_ARCHIVE_BYTES)
        .await?;
    Ok(bytes.to_vec())
}

pub async fn delete_backup_file(backup: &SystemBackup) -> laravel::Result<()> {
    let disk = storage::disk(BACKUP_DISK)?;
    if disk.exists(&backup.filename).await? {
        disk.delete(&backup.filename).await?;
    }
    Ok(())
}

pub async fn restore_backup(
    archive_bytes: &[u8],
    filename: &str,
    actor_id: Option<Uuid>,
) -> laravel::Result<SystemBackup> {
    let app_version = env!("CARGO_PKG_VERSION").to_owned();

    let result = restore_inner(archive_bytes).await;
    match result {
        Ok(counts) => {
            create!(SystemBackup {
                filename: filename.to_owned(),
                app_version,
                backup_type: "RESTORE",
                status: "SUCCESS",
                detail: Some(serde_json::json!({ "restored_counts": counts })),
                created_by: actor_id,
            })
            .await
        }
        Err(err) => {
            let _ = create!(SystemBackup {
                filename: filename.to_owned(),
                app_version,
                backup_type: "RESTORE",
                status: "FAILED",
                detail: Some(serde_json::json!({ "error": err.to_string() })),
                created_by: actor_id,
            })
            .await;
            Err(err)
        }
    }
}

fn read_zip_string_limited<R: Read + std::io::Seek>(
    zip: &mut ZipArchive<R>,
    name: &str,
    max_bytes: u64,
    missing_msg: &str,
    read_msg: &str,
) -> laravel::Result<String> {
    let entry = zip
        .by_name(name)
        .map_err(|_| laravel::Error::msg(missing_msg))?;
    let mut buf = Vec::new();
    entry
        .take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|_| laravel::Error::msg(read_msg))?;
    if buf.len() as u64 > max_bytes {
        return Err(laravel::Error::msg(format!(
            "Ukuran entri `{name}` melebihi batas aman dekompresi."
        )));
    }
    String::from_utf8(buf).map_err(|_| laravel::Error::msg(read_msg))
}

async fn restore_inner(archive_bytes: &[u8]) -> laravel::Result<HashMap<String, usize>> {
    let mut zip = ZipArchive::new(Cursor::new(archive_bytes))
        .map_err(|_| laravel::Error::msg("Arsip backup tidak valid atau korup."))?;

    let manifest_raw = read_zip_string_limited(
        &mut zip,
        "manifest.json",
        MAX_MANIFEST_BYTES,
        "Arsip tidak berisi manifest.json.",
        "Gagal membaca manifest.json.",
    )?;

    let manifest: BackupManifest = serde_json::from_str(&manifest_raw)
        .map_err(|_| laravel::Error::msg("Format manifest.json tidak valid."))?;

    if manifest.version != BACKUP_FORMAT_VERSION {
        return Err(laravel::Error::msg(format!(
            "Versi backup {} tidak didukung.",
            manifest.version
        )));
    }

    let payload_enc = read_zip_string_limited(
        &mut zip,
        "payload.enc",
        MAX_PAYLOAD_BYTES,
        "Arsip tidak berisi payload.enc.",
        "Gagal membaca payload.enc.",
    )?;

    let plaintext = crypt::decrypt_string(&payload_enc).map_err(|_| {
        laravel::Error::msg(
            "Dekripsi gagal: file telah dimodifikasi atau dienkripsi dengan APP_KEY berbeda.",
        )
    })?;

    if sha256_hex(plaintext.as_bytes()) != manifest.sha256 {
        return Err(laravel::Error::msg(
            "Checksum SHA-256 tidak cocok; integritas backup tidak valid.",
        ));
    }

    let payload: BackupPayload = serde_json::from_str(&plaintext)
        .map_err(|_| laravel::Error::msg("Struktur payload backup tidak valid."))?;

    let valid_user_ids: HashSet<Uuid> = User::query()
        .filter(User::deleted_at.is_null())
        .pluck(User::id)
        .await?
        .into_iter()
        .collect();
    let fallback_user = User::query()
        .filter(User::deleted_at.is_null())
        .first()
        .await?
        .map(|u| u.id)
        .ok_or_else(|| laravel::Error::msg("Tidak ada akun staf aktif untuk kepemilikan bank soal."))?;

    db::transaction(async |_| {
        for r in &payload.school_profiles {
            db::query!(
                "INSERT INTO school_profiles (id, school_name, education_level, npsn_nsm, address, phone, email, headmaster_name, headmaster_nip, logo_path, letterhead_line_1, letterhead_line_2, active_academic_year, is_active, created_at, updated_at)
                 VALUES ({r.id}, {r.school_name}, {r.education_level}, {r.npsn_nsm}, {r.address}, {r.phone}, {r.email}, {r.headmaster_name}, {r.headmaster_nip}, {r.logo_path}, {r.letterhead_line_1}, {r.letterhead_line_2}, {r.active_academic_year}, {r.is_active}, {r.created_at}, {r.updated_at})
                 ON DUPLICATE KEY UPDATE
                   school_name = VALUES(school_name),
                   education_level = VALUES(education_level),
                   npsn_nsm = VALUES(npsn_nsm),
                   address = VALUES(address),
                   phone = VALUES(phone),
                   email = VALUES(email),
                   headmaster_name = VALUES(headmaster_name),
                   headmaster_nip = VALUES(headmaster_nip),
                   logo_path = VALUES(logo_path),
                   letterhead_line_1 = VALUES(letterhead_line_1),
                   letterhead_line_2 = VALUES(letterhead_line_2),
                   active_academic_year = VALUES(active_academic_year),
                   is_active = VALUES(is_active),
                   updated_at = VALUES(updated_at)"
            )
            .insert()
            .await?;
        }

        for r in &payload.settings {
            let val_json = serde_json::to_string(&r.value)?;
            db::query!(
                "INSERT INTO settings (id, `key`, group_name, value, created_at, updated_at)
                 VALUES ({r.id}, {r.key_name}, {r.group_name}, {val_json}, {r.created_at}, {r.updated_at})
                 ON DUPLICATE KEY UPDATE
                   group_name = VALUES(group_name),
                   value = VALUES(value),
                   updated_at = VALUES(updated_at)"
            )
            .insert()
            .await?;
        }

        for r in &payload.religions {
            db::query!(
                "INSERT INTO religions (id, code, name, created_at, updated_at)
                 VALUES ({r.id}, {r.code}, {r.name}, {r.created_at}, {r.updated_at})
                 ON DUPLICATE KEY UPDATE code = VALUES(code), name = VALUES(name), updated_at = VALUES(updated_at)"
            )
            .insert()
            .await?;
        }

        for r in &payload.departments {
            db::query!(
                "INSERT INTO departments (id, code, name, deleted_by, deleted_at, created_at, updated_at)
                 VALUES ({r.id}, {r.code}, {r.name}, {r.deleted_by}, {r.deleted_at}, {r.created_at}, {r.updated_at})
                 ON DUPLICATE KEY UPDATE code = VALUES(code), name = VALUES(name), deleted_by = VALUES(deleted_by), deleted_at = VALUES(deleted_at), updated_at = VALUES(updated_at)"
            )
            .insert()
            .await?;
        }

        for r in &payload.subjects {
            db::query!(
                "INSERT INTO subjects (id, code, name, all_departments, religion_id, deleted_by, deleted_at, created_at, updated_at)
                 VALUES ({r.id}, {r.code}, {r.name}, {r.all_departments}, {r.religion_id}, {r.deleted_by}, {r.deleted_at}, {r.created_at}, {r.updated_at})
                 ON DUPLICATE KEY UPDATE code = VALUES(code), name = VALUES(name), all_departments = VALUES(all_departments), religion_id = VALUES(religion_id), deleted_by = VALUES(deleted_by), deleted_at = VALUES(deleted_at), updated_at = VALUES(updated_at)"
            )
            .insert()
            .await?;
        }

        for r in &payload.subject_departments {
            db::query!(
                "INSERT IGNORE INTO subject_departments (subject_id, department_id) VALUES ({r.subject_id}, {r.department_id})"
            )
            .insert()
            .await?;
        }

        for r in &payload.subject_correctors {
            if valid_user_ids.contains(&r.user_id) {
                db::query!(
                    "INSERT IGNORE INTO subject_correctors (subject_id, user_id) VALUES ({r.subject_id}, {r.user_id})"
                )
                .insert()
                .await?;
            }
        }

        for r in &payload.groups {
            let no_parent: Option<Uuid> = None;
            db::query!(
                "INSERT INTO `groups` (id, parent_id, name, deleted_by, deleted_at, created_at, updated_at)
                 VALUES ({r.id}, {no_parent}, {r.name}, {r.deleted_by}, {r.deleted_at}, {r.created_at}, {r.updated_at})
                 ON DUPLICATE KEY UPDATE name = VALUES(name), deleted_by = VALUES(deleted_by), deleted_at = VALUES(deleted_at), updated_at = VALUES(updated_at)"
            )
            .insert()
            .await?;
        }
        for r in &payload.groups {
            if r.parent_id.is_some() {
                db::query!("UPDATE `groups` SET parent_id = {r.parent_id} WHERE id = {r.id}")
                    .update()
                    .await?;
            }
        }

        for r in &payload.students {
            db::query!(
                "INSERT INTO students (id, exam_number, name, session_number, religion_id, department_id, password_hash, card_password_encrypted, status, block_reason, antiblock, deleted_by, deleted_at, created_at, updated_at)
                 VALUES ({r.id}, {r.exam_number}, {r.name}, {r.session_number}, {r.religion_id}, {r.department_id}, {r.password_hash}, {r.card_password_encrypted}, {r.status}, {r.block_reason}, {r.antiblock}, {r.deleted_by}, {r.deleted_at}, {r.created_at}, {r.updated_at})
                 ON DUPLICATE KEY UPDATE
                   exam_number = VALUES(exam_number),
                   name = VALUES(name),
                   session_number = VALUES(session_number),
                   religion_id = VALUES(religion_id),
                   department_id = VALUES(department_id),
                   password_hash = VALUES(password_hash),
                   card_password_encrypted = VALUES(card_password_encrypted),
                   status = VALUES(status),
                   block_reason = VALUES(block_reason),
                   antiblock = VALUES(antiblock),
                   deleted_by = VALUES(deleted_by),
                   deleted_at = VALUES(deleted_at),
                   updated_at = VALUES(updated_at)"
            )
            .insert()
            .await?;
        }

        for r in &payload.group_members {
            db::query!(
                "INSERT INTO group_members (id, group_id, student_id, deleted_by, deleted_at, created_at, updated_at)
                 VALUES ({r.id}, {r.group_id}, {r.student_id}, {r.deleted_by}, {r.deleted_at}, {r.created_at}, {r.updated_at})
                 ON DUPLICATE KEY UPDATE group_id = VALUES(group_id), student_id = VALUES(student_id), deleted_by = VALUES(deleted_by), deleted_at = VALUES(deleted_at), updated_at = VALUES(updated_at)"
            )
            .insert()
            .await?;
        }

        for r in &payload.media_directories {
            let creator = r.created_by.filter(|u| valid_user_ids.contains(u));
            db::query!(
                "INSERT INTO media_directories (id, name, slug, created_by, deleted_by, deleted_at, created_at, updated_at)
                 VALUES ({r.id}, {r.name}, {r.slug}, {creator}, {r.deleted_by}, {r.deleted_at}, {r.created_at}, {r.updated_at})
                 ON DUPLICATE KEY UPDATE name = VALUES(name), slug = VALUES(slug), created_by = VALUES(created_by), deleted_by = VALUES(deleted_by), deleted_at = VALUES(deleted_at), updated_at = VALUES(updated_at)"
            )
            .insert()
            .await?;
        }

        for r in &payload.media_files {
            db::query!(
                "INSERT INTO media_files (id, directory_id, filename, relative_path, mime_type, extension, size_bytes, deleted_by, deleted_at, created_at, updated_at)
                 VALUES ({r.id}, {r.directory_id}, {r.filename}, {r.relative_path}, {r.mime_type}, {r.extension}, {r.size_bytes}, {r.deleted_by}, {r.deleted_at}, {r.created_at}, {r.updated_at})
                 ON DUPLICATE KEY UPDATE directory_id = VALUES(directory_id), filename = VALUES(filename), relative_path = VALUES(relative_path), mime_type = VALUES(mime_type), extension = VALUES(extension), size_bytes = VALUES(size_bytes), deleted_by = VALUES(deleted_by), deleted_at = VALUES(deleted_at), updated_at = VALUES(updated_at)"
            )
            .insert()
            .await?;
        }

        for r in &payload.question_banks {
            let author = if valid_user_ids.contains(&r.author_id) {
                r.author_id
            } else {
                fallback_user
            };
            let locked_by = r.locked_by.filter(|u| valid_user_ids.contains(u));
            let weights_str = serde_json::to_string(&r.weights_json)?;
            db::query!(
                "INSERT INTO question_banks (id, code, subject_id, author_id, directory_id, quota_pg, option_count_pg, quota_listening, option_count_listening, quota_essay, quota_pg_complex, quota_short_answer, quota_matching, quota_ordering, quota_true_false, quota_agree_disagree, weights_json, is_locked, lock_key, locked_by, deleted_by, deleted_at, created_at, updated_at)
                 VALUES ({r.id}, {r.code}, {r.subject_id}, {author}, {r.directory_id}, {r.quota_pg}, {r.option_count_pg}, {r.quota_listening}, {r.option_count_listening}, {r.quota_essay}, {r.quota_pg_complex}, {r.quota_short_answer}, {r.quota_matching}, {r.quota_ordering}, {r.quota_true_false}, {r.quota_agree_disagree}, {weights_str}, {r.is_locked}, {r.lock_key}, {locked_by}, {r.deleted_by}, {r.deleted_at}, {r.created_at}, {r.updated_at})
                 ON DUPLICATE KEY UPDATE
                   code = VALUES(code),
                   subject_id = VALUES(subject_id),
                   author_id = VALUES(author_id),
                   directory_id = VALUES(directory_id),
                   quota_pg = VALUES(quota_pg),
                   option_count_pg = VALUES(option_count_pg),
                   quota_listening = VALUES(quota_listening),
                   option_count_listening = VALUES(option_count_listening),
                   quota_essay = VALUES(quota_essay),
                   quota_pg_complex = VALUES(quota_pg_complex),
                   quota_short_answer = VALUES(quota_short_answer),
                   quota_matching = VALUES(quota_matching),
                   quota_ordering = VALUES(quota_ordering),
                   quota_true_false = VALUES(quota_true_false),
                   quota_agree_disagree = VALUES(quota_agree_disagree),
                   weights_json = VALUES(weights_json),
                   is_locked = VALUES(is_locked),
                   lock_key = VALUES(lock_key),
                   locked_by = VALUES(locked_by),
                   deleted_by = VALUES(deleted_by),
                   deleted_at = VALUES(deleted_at),
                   updated_at = VALUES(updated_at)"
            )
            .insert()
            .await?;
        }

        for r in &payload.adaptive_question_banks {
            db::query!(
                "INSERT INTO adaptive_question_banks (id, subject_id, code, name, max_pg, deleted_by, deleted_at, created_at, updated_at)
                 VALUES ({r.id}, {r.subject_id}, {r.code}, {r.name}, {r.max_pg}, {r.deleted_by}, {r.deleted_at}, {r.created_at}, {r.updated_at})
                 ON DUPLICATE KEY UPDATE subject_id = VALUES(subject_id), code = VALUES(code), name = VALUES(name), max_pg = VALUES(max_pg), deleted_by = VALUES(deleted_by), deleted_at = VALUES(deleted_at), updated_at = VALUES(updated_at)"
            )
            .insert()
            .await?;
        }

        for r in &payload.questions {
            db::query!(
                "INSERT INTO questions (id, question_bank_id, question_type, layout, case_sensitive, is_rtl, prompt_html, reference_html, audio_path, max_audio_plays, direction, analysis_json, deleted_by, deleted_at, created_at, updated_at)
                 VALUES ({r.id}, {r.question_bank_id}, {r.question_type}, {r.layout}, {r.case_sensitive}, {r.is_rtl}, {r.prompt_html}, {r.reference_html}, {r.audio_path}, {r.max_audio_plays}, {r.direction}, {r.analysis_json}, {r.deleted_by}, {r.deleted_at}, {r.created_at}, {r.updated_at})
                 ON DUPLICATE KEY UPDATE
                   question_bank_id = VALUES(question_bank_id),
                   question_type = VALUES(question_type),
                   layout = VALUES(layout),
                   case_sensitive = VALUES(case_sensitive),
                   is_rtl = VALUES(is_rtl),
                   prompt_html = VALUES(prompt_html),
                   reference_html = VALUES(reference_html),
                   audio_path = VALUES(audio_path),
                   max_audio_plays = VALUES(max_audio_plays),
                   direction = VALUES(direction),
                   analysis_json = VALUES(analysis_json),
                   deleted_by = VALUES(deleted_by),
                   deleted_at = VALUES(deleted_at),
                   updated_at = VALUES(updated_at)"
            )
            .insert()
            .await?;
        }

        for r in &payload.question_options {
            let meta_str = r
                .meta_json
                .as_ref()
                .map(serde_json::to_string)
                .transpose()?;
            db::query!(
                "INSERT INTO question_options (id, question_id, sort_order, option_html, is_correct, meta_json, deleted_by, deleted_at, created_at, updated_at)
                 VALUES ({r.id}, {r.question_id}, {r.sort_order}, {r.option_html}, {r.is_correct}, {meta_str}, {r.deleted_by}, {r.deleted_at}, {r.created_at}, {r.updated_at})
                 ON DUPLICATE KEY UPDATE
                   question_id = VALUES(question_id),
                   sort_order = VALUES(sort_order),
                   option_html = VALUES(option_html),
                   is_correct = VALUES(is_correct),
                   meta_json = VALUES(meta_json),
                   deleted_by = VALUES(deleted_by),
                   deleted_at = VALUES(deleted_at),
                   updated_at = VALUES(updated_at)"
            )
            .insert()
            .await?;
        }

        Ok::<_, laravel::Error>(())
    })
    .await?;

    Ok(manifest.counts)
}
