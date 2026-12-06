use laravel::http::Download;
use laravel::prelude::*;

use crate::http::handlers::grading::{build_template_rows, can_grade_bank, corrector_subject_ids};
use crate::http::handlers::reports::{
    build_absensi_rows, build_berita_acara_rows, build_capaian_export, build_event_ledger_data,
    build_schedule_results_export,
};
use crate::models::{
    ExamEvent, ExamSchedule, QuestionBank, SchoolProfile, SystemBackup, User, UserRole,
};
use crate::services::backup::read_backup_bytes;
use crate::services::excel_export::{
    build_capaian_excel, build_essay_grading_template, build_event_ledger_excel,
    build_schedule_results_excel,
};
use crate::services::pdf_export::{SchoolLetterhead, build_absensi_pdf, build_berita_acara_pdf};

const XLSX_MIME: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet";
const PDF_MIME: &str = "application/pdf";

#[laravel::query]
pub struct AbsensiPdfQuery {
    pub session: Option<i8>,
}

fn sanitize_filename_part(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    cleaned.trim_matches('-').to_owned()
}

pub async fn essay_template(
    Authenticated(user): Authenticated<User>,
    question_bank: QuestionBank,
) -> laravel::Result<Download> {
    laravel::abort_unless(can_grade_bank(&user, &question_bank).await?, 403)?;

    let rows = build_template_rows(question_bank.id).await?;
    let bytes = build_essay_grading_template(&question_bank.code, &rows)?;
    let filename = format!(
        "template-koreksi-{}.xlsx",
        sanitize_filename_part(&question_bank.code)
    );

    Ok(Download::new(filename, bytes).content_type(XLSX_MIME))
}

pub async fn schedule_results_excel(
    Authenticated(user): Authenticated<User>,
    exam_schedule: ExamSchedule,
) -> laravel::Result<Download> {
    let rows = build_schedule_results_export(&user, &exam_schedule).await?;
    let bytes = build_schedule_results_excel(&exam_schedule.alias, &rows)?;
    let filename = format!(
        "hasil-ujian-{}.xlsx",
        sanitize_filename_part(&exam_schedule.alias)
    );

    Ok(Download::new(filename, bytes).content_type(XLSX_MIME))
}

pub async fn schedule_capaian_excel(
    Authenticated(user): Authenticated<User>,
    exam_schedule: ExamSchedule,
    question_bank: QuestionBank,
) -> laravel::Result<Download> {
    if user.role == UserRole::Guru {
        let subjects = corrector_subject_ids(&user).await?;
        let allowed = question_bank.author_id == user.id || subjects.contains(&question_bank.subject_id);
        laravel::abort_unless(allowed, 403)?;
    }

    let (labels, rows) = build_capaian_export(&exam_schedule, &question_bank).await?;
    let bytes = build_capaian_excel(&exam_schedule.alias, &question_bank.code, &labels, &rows)?;
    let filename = format!(
        "capaian-{}-{}.xlsx",
        sanitize_filename_part(&exam_schedule.alias),
        sanitize_filename_part(&question_bank.code)
    );

    Ok(Download::new(filename, bytes).content_type(XLSX_MIME))
}

pub async fn event_ledger_excel(
    Authenticated(user): Authenticated<User>,
    exam_event: ExamEvent,
) -> laravel::Result<Download> {
    let (columns, rows) = build_event_ledger_data(&user, &exam_event).await?;
    let bytes = build_event_ledger_excel(&exam_event.name, &columns, &rows)?;
    let filename = format!(
        "ledger-event-{}.xlsx",
        sanitize_filename_part(&exam_event.name)
    );

    Ok(Download::new(filename, bytes).content_type(XLSX_MIME))
}

pub async fn schedule_absensi_pdf(
    Authenticated(_user): Authenticated<User>,
    exam_schedule: ExamSchedule,
    Query(query): Query<AbsensiPdfQuery>,
) -> laravel::Result<Download> {
    let school = SchoolProfile::active()
        .await?
        .as_ref()
        .map_or_else(SchoolLetterhead::default, SchoolLetterhead::from);
    let (session_label, rows) = build_absensi_rows(&exam_schedule, query.session).await?;
    let bytes = build_absensi_pdf(&school, &exam_schedule, &session_label, &rows);
    let filename = format!(
        "absensi-{}.pdf",
        sanitize_filename_part(&exam_schedule.alias)
    );

    Ok(Download::new(filename, bytes).content_type(PDF_MIME))
}

pub async fn event_berita_acara_pdf(
    Authenticated(_user): Authenticated<User>,
    exam_event: ExamEvent,
) -> laravel::Result<Download> {
    let school = SchoolProfile::active()
        .await?
        .as_ref()
        .map_or_else(SchoolLetterhead::default, SchoolLetterhead::from);
    let rows = build_berita_acara_rows(&exam_event).await?;
    let bytes = build_berita_acara_pdf(&school, &exam_event, &rows);
    let filename = format!(
        "berita-acara-{}.pdf",
        sanitize_filename_part(&exam_event.name)
    );

    Ok(Download::new(filename, bytes).content_type(PDF_MIME))
}

pub async fn system_backup_file(
    Authenticated(_user): Authenticated<User>,
    system_backup: SystemBackup,
) -> laravel::Result<Download> {
    let bytes = match read_backup_bytes(&system_backup).await {
        Ok(b) => b,
        Err(_) => return Err(laravel::abort(404)),
    };
    Ok(Download::new(system_backup.filename, bytes).content_type("application/octet-stream"))
}
