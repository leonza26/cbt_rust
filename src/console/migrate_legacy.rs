use std::path::PathBuf;

use laravel::console::{Console, command};
use laravel::container::Inject;
use laravel::db::DatabaseManager;

use crate::services::legacy_migrator::{LegacyMigrationOptions, run_migration};

/// Migrasi idempoten data CBT lama (`exo_cbt`) ke skema DiniyahCBT.
#[command("cbt:migrate-legacy")]
pub async fn migrate_legacy(
    #[arg(long, default_value = "exo_cbt")] source_db: String,
    #[arg(long)] sql_file: Option<PathBuf>,
    #[arg(long)] media_source: Option<PathBuf>,
    #[arg(long)] dry_run: bool,
    #[arg(long)] copy_media: bool,
    #[arg(long)] include_results: bool,
    #[arg(long)] detect_rtl: bool,
    db_manager: Inject<DatabaseManager>,
    console: &mut Console,
) -> laravel::Result<()> {
    console.info(format!(
        "Memulai migrasi legacy ({})...",
        if dry_run { "DRY RUN" } else { "EKSEKUSI NYATA" }
    ));

    let opts = LegacyMigrationOptions {
        source_db,
        sql_file,
        media_source,
        dry_run,
        copy_media,
        include_results,
        detect_rtl,
    };

    let report = run_migration(&db_manager, &opts).await?;

    console.line(format!("Sumber        : {}", report.source_label));
    console.line(format!("Mode          : {}", if report.dry_run { "Dry-run (tanpa tulis DB)" } else { "Tulis ke DB tujuan" }));
    console.line(format!("Users         : {}", report.users));
    console.line(format!("Religions     : {}", report.religions));
    console.line(format!("Departments   : {}", report.departments));
    console.line(format!("Subjects      : {}", report.subjects));
    console.line(format!("Groups        : {} (Members: {})", report.groups, report.group_members));
    console.line(format!("Students      : {}", report.students));
    console.line(format!(
        "Media         : {} dirs, {} files (Disalin: {}, Hilang: {})",
        report.media_directories,
        report.media_files,
        report.copied_media_count,
        report.missing_media_files.len()
    ));
    console.line(format!(
        "Bank & Soal   : {} banks ({} adaptif), {} soal, {} opsi",
        report.question_banks,
        report.adaptive_question_banks,
        report.questions,
        report.question_options
    ));
    console.line(format!(
        "Ujian         : {} events, {} schedules, {} penugasan sesi",
        report.exam_events, report.exam_schedules, report.schedule_sessions
    ));
    if include_results {
        console.line(format!(
            "Hasil (--include-results): {} ujian siswa, {} jawaban, {} nilai esai, {} nilai argumen, {} hasil",
            report.student_exams,
            report.student_answers,
            report.essay_grades,
            report.argument_grades,
            report.exam_results
        ));
    }
    console.line(format!(
        "URL Rewrite   : {} URL IP LAN -> /media/... (RTL terdeteksi: {}, Dilewati idempoten: {})",
        report.rewritten_urls_count, report.rtl_detected_count, report.skipped_existing_count
    ));

    if !report.sample_rewritten_urls.is_empty() {
        console.step("Contoh URL media ter-rewrite:");
        for sample in &report.sample_rewritten_urls {
            console.line(format!("  - {sample}"));
        }
    }

    if !report.missing_media_files.is_empty() {
        console.warn(format!(
            "{} file media tidak ditemukan pada --media-source (maks 30 ditampilkan):",
            report.missing_media_files.len()
        ));
        for missing in &report.missing_media_files {
            console.line(format!("  - {missing}"));
        }
    }

    console.success("Migrasi legacy selesai.");
    Ok(())
}
