use app::models::{ExamGlobalSettings, SchoolProfile, Setting, User};
use laravel::http::client::Attachment;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admin_can_update_school_profile_and_upload_master_logo(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let admin = User::factory().admin().create().await?;

    let response = app
        .post("/settings/school-profile")
        .acting_as(&admin)
        .attach("logo", Attachment::fake_image("logo.png", 256, 256))
        .form([
            ("school_name", "MTs Diniyah Puteri Pekanbaru"),
            ("education_level", "MTs"),
            ("npsn_nsm", "121214710001"),
            ("active_academic_year", "2026/2027"),
            ("headmaster_name", "Ustadzah Amina, M.Pd"),
            ("letterhead_line_1", "YAYASAN DINIYAH PUTERI"),
            ("letterhead_line_2", "MTS DINIYAH PUTERI PEKANBARU"),
            ("remove_logo", "false"),
        ])
        .await;

    response
        .assert_redirect()
        .assert_session_has("status", "Profil sekolah dan identitas berhasil diperbarui.");

    let profile = SchoolProfile::active().await?.expect("active profile");
    assert_eq!(profile.school_name, "MTs Diniyah Puteri Pekanbaru");
    assert_eq!(profile.education_level, "MTs");

    let logo_path = profile.logo_path.expect("logo_path saved");
    assert!(logo_path.starts_with("/media/branding/"));

    let rel_path = logo_path.strip_prefix("/media/").expect("relative media path");
    disk.assert_exists(rel_path).await;

    app.assert_database_has(
        "audit_logs",
        json!({
            "actor_id": admin.id.to_string(),
            "action": "school_profile.update",
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn admin_can_update_global_exam_settings_and_guru_is_forbidden(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let guru = User::factory().guru().create().await?;

    app.post("/settings/school-profile")
        .acting_as(&guru)
        .form([
            ("school_name", "Unauthorized School"),
            ("education_level", "MA"),
            ("active_academic_year", "2026/2027"),
        ])
        .await
        .assert_forbidden();

    app.post("/settings/exam")
        .acting_as(&admin)
        .form([
            ("token_ttl_seconds", "600"),
            ("default_max_tab_leaves", "2"),
            ("welcome_message", "Selamat mengerjakan ujian."),
            ("finish_message", "Ujian selesai."),
        ])
        .await
        .assert_redirect()
        .assert_session_has("status", "Pengaturan ujian global berhasil disimpan.");

    let loaded: ExamGlobalSettings = Setting::exam_global().await?;
    assert_eq!(loaded.token_ttl_seconds, 600);
    assert_eq!(loaded.default_max_tab_leaves, 2);
    assert_eq!(loaded.welcome_message, "Selamat mengerjakan ujian.");

    Ok(())
}
