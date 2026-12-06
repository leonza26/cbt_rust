use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::str::{self, Uuid};
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{AuditLog, MediaDirectory, MediaDirectoryPolicy, MediaFile, User, UserRole};
use crate::services::media::{
    encode_image_to_webp, is_supported_image_ext, normalize_audio_ext, slugify_directory,
};

#[laravel::query]
pub struct MediaQuery {
    pub directory: Option<Uuid>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct StoreMediaDirectory {
    #[validate(required, max_length(255))]
    pub name: String,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UploadMediaFile {
    #[validate(required, exists(MediaDirectory::id, filter = MediaDirectory::deleted_at.is_null()))]
    pub directory_id: Uuid,
    #[validate(required, file, max_kilobytes(15360))]
    pub file: UploadedFile,
}

#[derive(Serialize)]
pub struct MediaFileDto {
    pub id: Uuid,
    pub directory_id: Uuid,
    pub filename: String,
    pub relative_path: String,
    pub url: String,
    pub mime_type: String,
    pub extension: String,
    pub size_bytes: i64,
    pub is_image: bool,
    pub is_audio: bool,
}

impl From<MediaFile> for MediaFileDto {
    fn from(file: MediaFile) -> Self {
        let is_image = file.mime_type.starts_with("image/");
        let is_audio = file.mime_type.starts_with("audio/");
        let url = format!("/media/{}", file.relative_path);
        Self {
            id: file.id,
            directory_id: file.directory_id,
            filename: file.filename,
            relative_path: file.relative_path,
            url,
            mime_type: file.mime_type,
            extension: file.extension,
            size_bytes: file.size_bytes,
            is_image,
            is_audio,
        }
    }
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(query): Query<MediaQuery>,
) -> laravel::Result<Page> {
    let mut dir_query = MediaDirectory::query().filter(MediaDirectory::deleted_at.is_null());
    if user.role == UserRole::Guru {
        dir_query = dir_query.filter(
            MediaDirectory::created_by.is_null() | MediaDirectory::created_by.eq(user.id),
        );
    }

    let directories = dir_query.order_by(MediaDirectory::name.asc()).get().await?;
    let selected_id = query
        .directory
        .filter(|id| directories.iter().any(|d| d.id == *id))
        .or_else(|| directories.first().map(|d| d.id));

    let files: Vec<MediaFileDto> = if let Some(dir_id) = selected_id {
        MediaFile::query()
            .filter(MediaFile::directory_id.eq(dir_id))
            .filter(MediaFile::deleted_at.is_null())
            .order_by(MediaFile::created_at.desc())
            .get()
            .await?
            .into_iter()
            .map(MediaFileDto::from)
            .collect()
    } else {
        Vec::new()
    };

    Ok(inertia::render(
        "BankSoal/MediaManager",
        props! {
            directories => directories,
            selectedDirectoryId => selected_id,
            files => files,
        },
    ))
}

pub async fn directory_files_json(
    Authenticated(user): Authenticated<User>,
    directory: MediaDirectory,
) -> laravel::Result<Json<Vec<MediaFileDto>>> {
    if directory.deleted_at.is_some() {
        laravel::abort!(404);
    }
    user.authorize(MediaDirectoryPolicy::manage, &directory).await?;

    let files = MediaFile::query()
        .filter(MediaFile::directory_id.eq(directory.id))
        .filter(MediaFile::deleted_at.is_null())
        .order_by(MediaFile::created_at.desc())
        .get()
        .await?
        .into_iter()
        .map(MediaFileDto::from)
        .collect();

    Ok(Json(files))
}

pub async fn store_directory(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<StoreMediaDirectory>,
) -> laravel::Result<Redirect> {
    let base_slug = slugify_directory(&form.name);
    let slug = if MediaDirectory::first_where(MediaDirectory::slug.eq(&base_slug))
        .await?
        .is_some()
    {
        format!("{base_slug}-{}", str::random(4).to_ascii_lowercase())
    } else {
        base_slug
    };

    let created = create!(MediaDirectory {
        name: form.name.trim(),
        slug: &slug,
        created_by: Some(user.id),
    })
    .await?;

    Ok(Redirect::to(format!("/media?directory={}", created.id))
        .with("status", "Direktori media berhasil dibuat."))
}

pub async fn destroy_directory(
    Authenticated(user): Authenticated<User>,
    mut directory: MediaDirectory,
) -> laravel::Result<Redirect> {
    user.authorize(MediaDirectoryPolicy::manage, &directory).await?;

    let now = laravel::now();
    let files = MediaFile::query()
        .filter(MediaFile::directory_id.eq(directory.id))
        .filter(MediaFile::deleted_at.is_null())
        .get()
        .await?;

    let disk = storage::disk("media")?;
    for f in &files {
        let _ = disk.delete(&f.relative_path).await;
    }

    update!(MediaFile::query().filter(MediaFile::directory_id.eq(directory.id)) {
        deleted_at: Some(now.clone()),
        deleted_by: Some(user.id),
    })
    .await?;

    update!(directory {
        deleted_at: Some(now),
        deleted_by: Some(user.id),
    })
    .await?;

    Ok(Redirect::to("/media").with("status", "Direktori media berhasil dihapus."))
}

pub async fn upload_file(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<UploadMediaFile>,
) -> laravel::Result<Redirect> {
    let directory = MediaDirectory::find_or_fail(form.directory_id).await?;
    if directory.deleted_at.is_some() {
        laravel::abort!(404);
    }
    user.authorize(MediaDirectoryPolicy::manage, &directory).await?;

    let stored = store_uploaded_media(&directory, &form.file).await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "media.upload",
        "media_files",
        Some(stored.id.to_string()),
        Some(serde_json::json!({ "relative_path": stored.relative_path })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("File {} berhasil diunggah.", stored.filename)))
}

/// Helper bersama untuk menyimpan gambar (auto-WebP) maupun audio ke disk `media` + tabel `media_files`.
pub async fn store_uploaded_media(
    directory: &MediaDirectory,
    file: &UploadedFile,
) -> laravel::Result<MediaFile> {
    let detected_ext = file
        .extension()
        .or_else(|| file.client_extension())
        .unwrap_or("")
        .to_owned();
    let raw_bytes = file.bytes().await?;
    let id_part = str::uuid7().to_string();

    let (filename, mime_type, extension, payload_bytes) = if is_supported_image_ext(&detected_ext)
        || file.content_type().is_some_and(|ct| ct.starts_with("image/"))
    {
        let webp_bytes = encode_image_to_webp(&raw_bytes)?;
        (
            format!("{id_part}.webp"),
            "image/webp".to_owned(),
            "webp".to_owned(),
            webp_bytes,
        )
    } else if let Some(audio_ext) = normalize_audio_ext(&detected_ext)
        .or_else(|| file.client_extension().and_then(normalize_audio_ext))
    {
        let mime = match audio_ext {
            "mp3" => "audio/mpeg",
            "wav" => "audio/wav",
            "ogg" => "audio/ogg",
            "m4a" => "audio/mp4",
            _ => "application/octet-stream",
        };
        (
            format!("{id_part}.{audio_ext}"),
            mime.to_owned(),
            audio_ext.to_owned(),
            raw_bytes,
        )
    } else {
        invalid!(file => "Format file tidak didukung. Gunakan gambar (PNG/JPG/GIF/WebP) atau audio (MP3/WAV/OGG/M4A).");
    };

    let relative_path = format!("{}/{}", directory.slug, filename);
    let size_bytes = payload_bytes.len() as i64;
    storage::disk("media")?.put(&relative_path, payload_bytes).await?;

    create!(MediaFile {
        directory_id: directory.id,
        filename: &filename,
        relative_path: &relative_path,
        mime_type: &mime_type,
        extension: &extension,
        size_bytes,
    })
    .await
}

pub async fn destroy_file(
    Authenticated(user): Authenticated<User>,
    mut file: MediaFile,
) -> laravel::Result<Redirect> {
    let directory = MediaDirectory::find_or_fail(file.directory_id).await?;
    user.authorize(MediaDirectoryPolicy::manage, &directory).await?;

    let _ = storage::disk("media")?.delete(&file.relative_path).await;

    let id = file.id.to_string();
    update!(file {
        deleted_at: Some(laravel::now()),
        deleted_by: Some(user.id),
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "media.delete",
        "media_files",
        Some(id),
        None,
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "File media berhasil dihapus."))
}
