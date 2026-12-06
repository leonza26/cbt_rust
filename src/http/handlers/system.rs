use std::collections::HashMap;

use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::prelude::*;
use laravel::storage;
use laravel::str::Uuid;
use laravel::time::ToSpan;
use laravel::url;
use laravel::validation::invalid;
use serde::Serialize;

use crate::http::handlers::downloads;
use crate::models::{AuditLog, SystemBackup, User};
use crate::services::backup;

#[laravel::input]
#[validate(authenticated)]
pub struct RestoreBackupInput {
    #[validate(required, max_kilobytes(65536))]
    pub file: UploadedFile,
}

#[laravel::query]
pub struct AuditLogFilters {
    pub q: Option<String>,
    pub role: Option<String>,
    pub action: Option<String>,
}

#[derive(Serialize)]
struct SystemBackupRowDto {
    id: i64,
    filename: String,
    app_version: String,
    backup_type: String,
    status: String,
    detail: Option<serde_json::Value>,
    creator_name: String,
    created_at: String,
    download_url: Option<String>,
}

#[derive(Serialize)]
struct AuditLogRowDto {
    id: i64,
    actor_name: String,
    actor_role: String,
    action: String,
    target_type: String,
    target_id: Option<String>,
    metadata: Option<serde_json::Value>,
    ip_address: Option<String>,
    created_at: String,
}

pub async fn backups_index() -> laravel::Result<Page> {
    let rows = SystemBackup::query()
        .with(SystemBackup::creator)
        .order_by(SystemBackup::id.desc())
        .limit(50)
        .get()
        .await?;

    let disk = storage::disk("backups")?;
    let mut items = Vec::with_capacity(rows.len());

    for b in rows {
        let can_download = b.backup_type == "BACKUP"
            && b.status == "SUCCESS"
            && disk.exists(&b.filename).await.unwrap_or(false);
        let download_url = if can_download {
            Some(url::temporary_signed_route(
                downloads::system_backup_file,
                5.minutes(),
                &b,
            )?)
        } else {
            None
        };

        items.push(SystemBackupRowDto {
            id: b.id,
            filename: b.filename,
            app_version: b.app_version,
            backup_type: b.backup_type,
            status: b.status,
            detail: b.detail,
            creator_name: b
                .creator
                .as_ref()
                .map_or_else(|| "Sistem".to_owned(), |u| u.name.clone()),
            created_at: b.created_at.to_string(),
            download_url,
        });
    }

    Ok(inertia::render(
        "System/Backups",
        props! {
            backups => items,
        },
    ))
}

pub async fn create_backup(Authenticated(user): Authenticated<User>) -> laravel::Result<Redirect> {
    let record = backup::create_backup(Some(user.id)).await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "system.backup_created",
        "system_backups",
        Some(record.id.to_string()),
        Some(serde_json::json!({ "filename": record.filename })),
        None,
    )
    .await?;

    Ok(Redirect::back().with(
        "status",
        format!("Backup terenkripsi {} berhasil dibuat.", record.filename),
    ))
}

pub async fn restore_backup(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<RestoreBackupInput>,
) -> laravel::Result<Redirect> {
    let filename = form.file.client_name().to_owned();
    let lower = filename.to_ascii_lowercase();
    if !lower.ends_with(".diniyahbak") && !lower.ends_with(".zip") {
        invalid!(file => "File restore harus berekstensi .diniyahbak.");
    }

    let bytes = form.file.bytes().await?;
    let record = match backup::restore_backup(&bytes, &filename, Some(user.id)).await {
        Ok(r) => r,
        Err(err) => invalid!(file => format!("Restore gagal: {err}")),
    };

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "system.backup_restored",
        "system_backups",
        Some(record.id.to_string()),
        Some(serde_json::json!({ "filename": filename, "detail": record.detail })),
        None,
    )
    .await?;

    Ok(Redirect::back().with(
        "status",
        "Restore data terenkripsi berhasil dijalankan secara transaksional.",
    ))
}

pub async fn destroy_backup(
    Authenticated(user): Authenticated<User>,
    system_backup: SystemBackup,
) -> laravel::Result<Redirect> {
    let filename = system_backup.filename.clone();
    let id_str = system_backup.id.to_string();
    let _ = backup::delete_backup_file(&system_backup).await;
    system_backup.delete().await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "system.backup_deleted",
        "system_backups",
        Some(id_str),
        Some(serde_json::json!({ "filename": filename })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Arsip backup {filename} berhasil dihapus.")))
}

pub async fn audit_logs_index(Query(filters): Query<AuditLogFilters>) -> laravel::Result<Page> {
    let mut query = AuditLog::query();

    if let Some(q) = filters.q.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        query = query.filter(
            AuditLog::action.contains(q)
                | AuditLog::target_type.contains(q)
                | AuditLog::target_id.contains(q)
                | AuditLog::ip_address.contains(q),
        );
    }

    if let Some(role) = filters
        .role
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && *s != "all")
    {
        query = query.filter(AuditLog::actor_role.eq(role));
    }

    if let Some(action) = filters
        .action
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        query = query.filter(AuditLog::action.contains(action));
    }

    let paginator = query
        .order_by(AuditLog::id.desc())
        .paginate(25)
        .await?
        .with_query_string();

    let actor_ids: Vec<Uuid> = paginator
        .items()
        .iter()
        .filter_map(|log| log.actor_id)
        .collect();

    let actor_names: HashMap<Uuid, String> = if actor_ids.is_empty() {
        HashMap::new()
    } else {
        User::query()
            .filter(User::id.is_in(&actor_ids))
            .get()
            .await?
            .into_iter()
            .map(|u| (u.id, u.name))
            .collect()
    };

    let logs = paginator.map(|log| {
        let actor_name = log
            .actor_id
            .and_then(|id| actor_names.get(&id).cloned())
            .unwrap_or_else(|| {
                if log.actor_role == "peserta" {
                    "Peserta Ujian".to_owned()
                } else {
                    "Sistem CLI / Otomatis".to_owned()
                }
            });

        AuditLogRowDto {
            id: log.id,
            actor_name,
            actor_role: log.actor_role.clone(),
            action: log.action.clone(),
            target_type: log.target_type.clone(),
            target_id: log.target_id.clone(),
            metadata: log.metadata.clone(),
            ip_address: log.ip_address.clone(),
            created_at: log.created_at.to_string(),
        }
    });

    Ok(inertia::render(
        "System/AuditLogs",
        props! {
            logs => logs,
            filters => serde_json::json!({
                "q": filters.q.unwrap_or_default(),
                "role": filters.role.unwrap_or_else(|| "all".to_owned()),
                "action": filters.action.unwrap_or_default(),
            }),
        },
    ))
}
