use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::storage;
use laravel::str;
use laravel::validation::ValidRequest;

use crate::models::{
    AuditLog, ExamGlobalSettings, SchoolProfile, SchoolProfilePolicy, Setting, User,
};

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSchoolProfile {
    #[validate(required, max_length(255))]
    pub school_name: String,
    #[validate(required, max_length(50))]
    pub education_level: String,
    #[validate(max_length(50))]
    pub npsn_nsm: Option<String>,
    #[validate(max_length(1000))]
    pub address: Option<String>,
    #[validate(max_length(50))]
    pub phone: Option<String>,
    #[validate(email, max_length(120))]
    pub email: Option<String>,
    #[validate(max_length(255))]
    pub headmaster_name: Option<String>,
    #[validate(max_length(50))]
    pub headmaster_nip: Option<String>,
    #[validate(max_length(255))]
    pub letterhead_line_1: Option<String>,
    #[validate(max_length(255))]
    pub letterhead_line_2: Option<String>,
    #[validate(required, max_length(30))]
    pub active_academic_year: String,
    #[validate(image, max_kilobytes(2048))]
    pub logo: Option<UploadedFile>,
    #[serde(default)]
    pub remove_logo: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateExamSettings {
    #[validate(min_value(60), max_value(86400))]
    pub token_ttl_seconds: u32,
    #[validate(min_value(1), max_value(20))]
    pub default_max_tab_leaves: u8,
    #[validate(required, max_length(1000))]
    pub welcome_message: String,
    #[validate(required, max_length(1000))]
    pub finish_message: String,
}

pub async fn show_school_profile() -> laravel::Result<Page> {
    let profile = match SchoolProfile::active().await? {
        Some(existing) => existing,
        None => {
            create!(SchoolProfile {
                school_name: "MA Diniyah Puteri Pekanbaru",
                education_level: "MA",
                active_academic_year: "2026/2027",
                is_active: true,
            })
            .await?
        }
    };

    let exam_global = Setting::exam_global().await?;

    Ok(inertia::render(
        "Settings/SchoolProfile",
        props! {
            profile => profile,
            examGlobal => exam_global,
        },
    ))
}

pub async fn update_school_profile(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<UpdateSchoolProfile>,
) -> laravel::Result<Redirect> {
    user.authorize(SchoolProfilePolicy::update, ()).await?;

    let (mut form, request) = input.into_parts();
    let ip = request.ip().to_string();

    let mut profile = match SchoolProfile::active().await? {
        Some(existing) => existing,
        None => {
            create!(SchoolProfile {
                school_name: &form.school_name,
                education_level: &form.education_level,
                active_academic_year: &form.active_academic_year,
                is_active: true,
            })
            .await?
        }
    };

    let mut next_logo_path = profile.logo_path.clone();

    if let Some(uploaded) = form.logo.take() {
        let ext = uploaded.extension().unwrap_or("png").to_owned();
        let filename = format!("logo-{}.{ext}", str::uuid7());
        let stored_path = uploaded.store_as("branding", filename).disk("media").await?;

        if let Some(old_rel) = profile
            .logo_path
            .as_deref()
            .and_then(|path| path.strip_prefix("/media/"))
        {
            let _ = storage::disk("media")?.delete(old_rel).await;
        }

        next_logo_path = Some(format!("/media/{stored_path}"));
    } else if form.remove_logo {
        if let Some(old_rel) = profile
            .logo_path
            .as_deref()
            .and_then(|path| path.strip_prefix("/media/"))
        {
            let _ = storage::disk("media")?.delete(old_rel).await;
        }
        next_logo_path = None;
    }

    update!(profile {
        school_name: form.school_name.trim(),
        education_level: form.education_level.trim(),
        npsn_nsm: form.npsn_nsm,
        address: form.address,
        phone: form.phone,
        email: form.email,
        headmaster_name: form.headmaster_name,
        headmaster_nip: form.headmaster_nip,
        logo_path: next_logo_path,
        letterhead_line_1: form.letterhead_line_1,
        letterhead_line_2: form.letterhead_line_2,
        active_academic_year: form.active_academic_year.trim(),
        is_active: true,
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "school_profile.update",
        "school_profiles",
        Some(profile.id.to_string()),
        Some(serde_json::json!({
            "school_name": profile.school_name,
            "education_level": profile.education_level,
            "has_logo": profile.logo_path.is_some(),
        })),
        Some(ip),
    )
    .await?;

    Ok(Redirect::back().with("status", "Profil sekolah dan identitas berhasil diperbarui."))
}

pub async fn update_exam_settings(
    Authenticated(user): Authenticated<User>,
    input: ValidRequest<UpdateExamSettings>,
) -> laravel::Result<Redirect> {
    user.authorize(SchoolProfilePolicy::update, ()).await?;

    let ip = input.request().ip().to_string();
    let settings = ExamGlobalSettings {
        token_ttl_seconds: input.token_ttl_seconds,
        default_max_tab_leaves: input.default_max_tab_leaves,
        welcome_message: input.welcome_message.trim().to_owned(),
        finish_message: input.finish_message.trim().to_owned(),
    };

    let row = Setting::upsert_exam_global(&settings).await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "settings.exam_global.update",
        "settings",
        Some(row.id.to_string()),
        Some(serde_json::json!({
            "token_ttl_seconds": settings.token_ttl_seconds,
            "default_max_tab_leaves": settings.default_max_tab_leaves,
        })),
        Some(ip),
    )
    .await?;

    Ok(Redirect::back().with("status", "Pengaturan ujian global berhasil disimpan."))
}
