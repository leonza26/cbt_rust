use std::sync::{Arc, Mutex};

use app::models::{Department, LegacyMigrationMap, Student, SystemBackup, User};
use app::services::backup;
use app::services::legacy_migrator::{
    LegacyMigrationOptions, detect_arabic_rtl, parse_sql_dump_tables, rewrite_legacy_media_urls,
    run_migration_from_dataset,
};
use laravel::db;
use laravel::hash;
use laravel::http::client::Attachment;
use laravel::model::{create, update};
use laravel::storage;
use laravel::str::Uuid;
use laravel::testing::prelude::*;

fn extract_path_and_query(full_url: &str) -> String {
    if let Some(pos) = full_url.find("/downloads/") {
        full_url[pos..].to_owned()
    } else {
        full_url.to_owned()
    }
}

#[laravel::test]
async fn encrypted_backup_signed_download_and_idempotent_restore(
    app: Application,
) -> laravel::Result<()> {
    let backups_disk = storage::fake("backups")?;
    let admin = User::factory().admin().create().await?;
    let guru = User::factory().guru().create().await?;

    let dept = create!(Department {
        code: "IPA-BAK",
        name: "Ilmu Pengetahuan Alam",
    })
    .await?;

    // Non-admin ditolak (403)
    app.get("/system/backups")
        .acting_as(&guru)
        .await
        .assert_forbidden();
    app.post("/system/backups")
        .acting_as(&guru)
        .await
        .assert_forbidden();

    // Admin membuat backup terenkripsi (.diniyahbak)
    app.post("/system/backups")
        .acting_as(&admin)
        .await
        .assert_redirect();

    let backup_row = SystemBackup::query()
        .order_by(SystemBackup::id.desc())
        .first()
        .await?
        .expect("backup recorded");
    assert_eq!(backup_row.backup_type, "BACKUP");
    assert_eq!(backup_row.status, "SUCCESS");
    assert!(backup_row.filename.ends_with(".diniyahbak"));
    backups_disk.assert_exists(&backup_row.filename).await;

    // Pastikan arsip backup TIDAK dapat diakses langsung melalui /media/*
    app.get(format!("/media/{}", backup_row.filename))
        .await
        .assert_not_found();

    // Ambil Signed URL unduhan backup
    let captured = Arc::new(Mutex::new(String::new()));
    let captured_ref = Arc::clone(&captured);
    app.get("/system/backups")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("System/Backups")
        .satisfies("backups.0.download_url", move |u: Option<String>| {
            *captured_ref.lock().expect("lock") = u.unwrap_or_default();
            true
        });

    let signed_dl = extract_path_and_query(&captured.lock().expect("lock"));
    let dl_res = app.get(&signed_dl).acting_as(&admin).await;
    dl_res
        .assert_ok()
        .assert_download(&backup_row.filename);
    assert!(dl_res.text().starts_with("PK"));

    // Unsigned download wajib 403
    app.get(format!("/downloads/system/backups/{}", backup_row.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    // File korup / dimodifikasi wajib ditolak saat restore
    app.post("/system/backups/restore")
        .acting_as(&admin)
        .attach(
            "file",
            Attachment::from_data(b"not-a-valid-backup".to_vec(), "rusak.diniyahbak"),
        )
        .await
        .assert_invalid(&["file"]);

    // Ubah data departemen lalu restore arsip valid melalui service bytes asli dari fake disk
    let raw_archive = backup::read_backup_bytes(&backup_row).await?;
    let mut dept_mut = dept.clone();
    update!(dept_mut {
        name: "Terubah Sementara",
    })
    .await?;

    app.post("/system/backups/restore")
        .acting_as(&admin)
        .attach(
            "file",
            Attachment::from_data(raw_archive, &backup_row.filename),
        )
        .await
        .assert_redirect();

    let restored_dept = Department::find_or_fail(dept.id).await?;
    assert_eq!(restored_dept.name, "Ilmu Pengetahuan Alam");

    app.assert_database_has(
        "audit_logs",
        json!({
            "actor_id": admin.id.to_string(),
            "action": "system.backup_restored",
        }),
    )
    .await;

    // Hapus backup
    app.delete(format!("/system/backups/{}", backup_row.id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert!(SystemBackup::find(backup_row.id).await?.is_none());

    Ok(())
}

#[laravel::test]
async fn audit_log_viewer_admin_only_and_filterable(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let proktor = User::factory().proktor().create().await?;

    app.get("/system/audit-logs")
        .acting_as(&proktor)
        .await
        .assert_forbidden();

    app.models_create_sample_audit(&admin).await?;

    app.get("/system/audit-logs?role=admin&q=audit.test")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("System/AuditLogs")
        .has("logs.data.0");

    Ok(())
}

#[allow(async_fn_in_trait)]
trait AuditSampleExt {
    async fn models_create_sample_audit(&self, admin: &User) -> laravel::Result<()>;
}

impl AuditSampleExt for Application {
    async fn models_create_sample_audit(&self, admin: &User) -> laravel::Result<()> {
        app::models::AuditLog::record(
            Some(admin.id),
            admin.role.as_str(),
            "audit.test.action",
            "users",
            Some(admin.id.to_string()),
            Some(json!({ "note": "sample" })),
            Some("127.0.0.1".to_owned()),
        )
        .await?;
        Ok(())
    }
}

#[laravel::test]
async fn legacy_migrator_rewrites_lan_urls_detects_rtl_and_is_idempotent(
    _app: Application,
) -> laravel::Result<()> {
    // 1. Uji unit rewrite LAN URL & RTL Arabic
    let sample_html = r#"<p>Perhatikan gambar: <img src="http://192.168.0.2/storage/public/pas-2025/soal1.webp"> dan <img src="https://192.168.0.3/storage/public/pas-2025/soal2.webp"></p>"#;
    let (rewritten, count) = rewrite_legacy_media_urls(sample_html);
    assert_eq!(count, 2);
    assert!(rewritten.contains(r#"src="/media/pas-2025/soal1.webp""#));
    assert!(rewritten.contains(r#"src="/media/pas-2025/soal2.webp""#));
    assert!(!rewritten.contains("192.168.0."));

    assert!(detect_arabic_rtl("<p>الذهاب إلى المدرسة صباحا</p>"));
    assert!(!detect_arabic_rtl("<p>Ibu kota negara Indonesia adalah Jakarta</p>"));

    // 2. Uji full pipeline parser + migrasi idempoten SQL dump mini
    let ag_id = "11111111-1111-4111-8111-111111111111";
    let jur_id = "22222222-2222-4222-8222-222222222222";
    let mat_id = "33333333-3333-4333-8333-333333333333";
    let stu_id = "44444444-4444-4444-8444-444444444444";
    let dir_id = "55555555-5555-4555-8555-555555555555";
    let bank_id = "66666666-6666-4666-8666-666666666666";
    let soal_id = "77777777-7777-4777-8777-777777777777";
    let opt_id = "88888888-8888-4888-8888-888888888888";
    let usr_id = "99999999-9999-4999-8999-999999999999";

    let mini_sql = format!(
        r#"
INSERT INTO `users` (`id`, `name`, `email`, `password`, `role`) VALUES
('{usr_id}', 'Guru Legacy', 'legacy.guru@diniyah.test', '$2y$10$92IXUNpkjO0rOQ5byMi.Ye4oKoEa3Ro9llC/.og/at2.uheWG/igi', 'guru');
INSERT INTO `agamas` (`id`, `kode`, `nama`) VALUES
('{ag_id}', 'ISL-LEG', 'Islam Legacy');
INSERT INTO `jurusans` (`id`, `kode`, `nama`, `deleted_by`, `deleted_at`) VALUES
('{jur_id}', 'IPA-LEG', 'IPA Legacy', NULL, NULL);
INSERT INTO `matpels` (`id`, `kode_mapel`, `jurusan_id`, `agama_id`, `correctors`, `nama`) VALUES
('{mat_id}', 'ARB-LEG', '["{jur_id}"]', '0', '["{usr_id}"]', 'Bahasa Arab Legacy');
INSERT INTO `pesertas` (`id`, `sesi`, `no_ujian`, `agama_id`, `jurusan_id`, `nama`, `password`, `status`, `antiblock`) VALUES
('{stu_id}', 2, '2025-LEG-001', '{ag_id}', '{jur_id}', 'Aisyah Legacy', 'RAHASIA99', 1, 0);
INSERT INTO `directories` (`id`, `name`, `slug`) VALUES
('{dir_id}', 'Media Legacy', 'media-legacy');
INSERT INTO `files` (`id`, `directory_id`, `dirname`, `filename`, `path`, `exstension`, `size`) VALUES
('aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaaa', '{dir_id}', 'media-legacy', 'gambar1.webp', 'public/media-legacy/gambar1.webp', 'webp', '2048');
INSERT INTO `banksoals` (`id`, `kode_banksoal`, `jumlah_soal`, `jumlah_pilihan`, `persen`, `matpel_id`, `author`, `directory_id`) VALUES
('{bank_id}', 'BANK-LEG-ARB', 1, 4, '{{"pilihan_ganda":100}}', '{mat_id}', '{usr_id}', '{dir_id}');
INSERT INTO `soals` (`id`, `banksoal_id`, `tipe_soal`, `case_sensitive`, `pertanyaan`, `layout`) VALUES
('{soal_id}', '{bank_id}', 1, 1, '<p>ما معنى هذا: <img src="http://192.168.0.2/storage/public/media-legacy/gambar1.webp"></p>', 1);
INSERT INTO `jawaban_soals` (`id`, `soal_id`, `text_jawaban`, `correct`) VALUES
('{opt_id}', '{soal_id}', '<p>Sekolah</p>', '1');
"#
    );

    let dataset = parse_sql_dump_tables(&mini_sql);
    let opts = LegacyMigrationOptions {
        detect_rtl: true,
        ..Default::default()
    };

    // Eksekusi pertama
    let r1 = run_migration_from_dataset(&dataset, &opts, "test-mini-sql".to_owned()).await?;
    assert_eq!(r1.students, 1);
    assert_eq!(r1.questions, 1);
    assert_eq!(r1.rewritten_urls_count, 1);
    assert_eq!(r1.rtl_detected_count, 1);
    assert_eq!(r1.skipped_existing_count, 0);

    // Pastikan password siswa di-hash & dienkripsi ulang secara aman
    let migrated_stu = Student::find_or_fail(stu_id.parse::<Uuid>().expect("uuid")).await?;
    assert_eq!(migrated_stu.exam_number, "2025-LEG-001");
    assert_eq!(
        migrated_stu.card_password_encrypted.as_deref().map(String::as_str),
        Some("RAHASIA99")
    );
    assert!(hash::check("RAHASIA99", &migrated_stu.password_hash).await);

    // Pastikan URL gambar LAN di soal berubah ke `/media/...` & `is_rtl = true`
    let q = db::query!("SELECT prompt_html, is_rtl FROM questions WHERE id = {soal_id}")
        .select_one()
        .await?
        .expect("question migrated");
    let prompt_html: String = q.try_get("prompt_html")?;
    let is_rtl: bool = q.try_get("is_rtl")?;
    assert!(prompt_html.contains("/media/media-legacy/gambar1.webp"));
    assert!(!prompt_html.contains("192.168.0.2"));
    assert!(is_rtl);

    // Eksekusi kedua harus 100% idempoten (0 insert baru, seluruh entitas di-skip)
    let r2 = run_migration_from_dataset(&dataset, &opts, "test-mini-sql".to_owned()).await?;
    assert_eq!(r2.students, 0);
    assert_eq!(r2.questions, 0);
    assert!(r2.skipped_existing_count >= 9);

    let maps_count = LegacyMigrationMap::query().count().await?;
    assert!(maps_count >= 9);

    Ok(())
}
