use rust_xlsxwriter::{Color, Format, FormatAlign, FormatBorder, Workbook, Worksheet};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct EssayTemplateRow {
    pub answer_id: String,
    pub question_kind: String,
    pub exam_number: String,
    pub student_name: String,
    pub question_text: String,
    pub student_answer_text: String,
    pub current_point: Option<f64>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ScheduleResultExportRow {
    pub exam_number: String,
    pub student_name: String,
    pub department_name: String,
    pub bank_code: String,
    pub pg_correct: i32,
    pub pg_wrong: i32,
    pub pg_complex_correct: i32,
    pub pg_complex_wrong: i32,
    pub listening_correct: i32,
    pub listening_wrong: i32,
    pub short_answer_correct: i32,
    pub short_answer_wrong: i32,
    pub matching_correct: i32,
    pub matching_wrong: i32,
    pub ordering_correct: i32,
    pub ordering_wrong: i32,
    pub true_false_correct: i32,
    pub true_false_wrong: i32,
    pub essay_score: f64,
    pub argument_score: f64,
    pub unanswered_count: i32,
    pub total_score: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct CapaianRow {
    pub exam_number: String,
    pub student_name: String,
    pub department_name: String,
    pub item_marks: Vec<String>,
    pub total_correct: usize,
    pub total_score: f64,
}

#[derive(Clone, Debug, Serialize)]
pub struct LedgerColumn {
    pub schedule_id: String,
    pub label: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct LedgerStudentRow {
    pub exam_number: String,
    pub student_name: String,
    pub department_name: String,
    pub scores: Vec<Option<f64>>,
    pub average_score: f64,
}

fn sanitize_sheet_name(raw: &str) -> String {
    let cleaned: String = raw
        .chars()
        .map(|c| match c {
            '\\' | '/' | '?' | '*' | '[' | ']' | ':' => '-',
            _ => c,
        })
        .collect();
    let trimmed = cleaned.trim();
    if trimmed.is_empty() {
        "Sheet1".to_owned()
    } else {
        trimmed.chars().take(31).collect()
    }
}

fn header_format() -> Format {
    Format::new()
        .set_bold()
        .set_font_color(Color::White)
        .set_background_color(Color::RGB(0x54A042))
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Center)
        .set_align(FormatAlign::VerticalCenter)
}

fn cell_format() -> Format {
    Format::new()
        .set_border(FormatBorder::Thin)
        .set_align(FormatAlign::Top)
}

fn num_format() -> Format {
    Format::new()
        .set_border(FormatBorder::Thin)
        .set_num_format("0.00")
        .set_align(FormatAlign::Right)
}

fn write_headers(sheet: &mut Worksheet, headers: &[(&str, f64)], fmt: &Format) -> laravel::Result<()> {
    for (col_idx, (title, width)) in headers.iter().enumerate() {
        let col = col_idx as u16;
        sheet
            .write_string_with_format(0, col, *title, fmt)
            .map_err(xlsx_err)?;
        sheet.set_column_width(col, *width).map_err(xlsx_err)?;
    }
    sheet.set_row_height(0, 24).map_err(xlsx_err)?;
    sheet.set_freeze_panes(1, 0).map_err(xlsx_err)?;
    Ok(())
}

fn xlsx_err(err: rust_xlsxwriter::XlsxError) -> laravel::Error {
    laravel::Error::msg(format!("Gagal membuat file Excel: {err}"))
}

pub fn build_essay_grading_template(
    bank_code: &str,
    rows: &[EssayTemplateRow],
) -> laravel::Result<Vec<u8>> {
    let mut wb = Workbook::new();
    let sheet = wb.add_worksheet();
    sheet
        .set_name(sanitize_sheet_name(&format!("Koreksi-{bank_code}")))
        .map_err(xlsx_err)?;

    let h_fmt = header_format();
    let c_fmt = cell_format().set_text_wrap();
    let n_fmt = num_format();

    write_headers(
        sheet,
        &[
            ("Answer ID", 38.0),
            ("Tipe", 12.0),
            ("No Ujian", 18.0),
            ("Nama Peserta", 28.0),
            ("Pertanyaan", 44.0),
            ("Jawaban Peserta", 48.0),
            ("Nilai Saat Ini", 15.0),
            ("Nilai Baru", 15.0),
        ],
        &h_fmt,
    )?;

    for (idx, row) in rows.iter().enumerate() {
        let r = (idx + 1) as u32;
        sheet
            .write_string_with_format(r, 0, &row.answer_id, &c_fmt)
            .map_err(xlsx_err)?;
        sheet
            .write_string_with_format(r, 1, &row.question_kind, &c_fmt)
            .map_err(xlsx_err)?;
        sheet
            .write_string_with_format(r, 2, &row.exam_number, &c_fmt)
            .map_err(xlsx_err)?;
        sheet
            .write_string_with_format(r, 3, &row.student_name, &c_fmt)
            .map_err(xlsx_err)?;
        sheet
            .write_string_with_format(r, 4, &row.question_text, &c_fmt)
            .map_err(xlsx_err)?;
        sheet
            .write_string_with_format(r, 5, &row.student_answer_text, &c_fmt)
            .map_err(xlsx_err)?;
        if let Some(pt) = row.current_point {
            sheet.write_number_with_format(r, 6, pt, &n_fmt).map_err(xlsx_err)?;
        } else {
            sheet.write_string_with_format(r, 6, "", &c_fmt).map_err(xlsx_err)?;
        }
        sheet.write_string_with_format(r, 7, "", &c_fmt).map_err(xlsx_err)?;
    }

    wb.save_to_buffer().map_err(xlsx_err)
}

pub fn build_schedule_results_excel(
    schedule_alias: &str,
    rows: &[ScheduleResultExportRow],
) -> laravel::Result<Vec<u8>> {
    let mut wb = Workbook::new();
    let sheet = wb.add_worksheet();
    sheet
        .set_name(sanitize_sheet_name(&format!("Hasil-{schedule_alias}")))
        .map_err(xlsx_err)?;

    let h_fmt = header_format();
    let c_fmt = cell_format();
    let n_fmt = num_format();

    write_headers(
        sheet,
        &[
            ("No", 6.0),
            ("No Ujian", 18.0),
            ("Nama Peserta", 28.0),
            ("Jurusan", 18.0),
            ("Bank Soal", 20.0),
            ("PG (B/S)", 12.0),
            ("PGK (B/S)", 12.0),
            ("Listening (B/S)", 15.0),
            ("Isian (B/S)", 13.0),
            ("Jodoh (B/S)", 13.0),
            ("Urut (B/S)", 12.0),
            ("B/S (B/S)", 12.0),
            ("Esai", 11.0),
            ("Argumen", 11.0),
            ("Kosong", 10.0),
            ("Nilai Akhir", 13.0),
        ],
        &h_fmt,
    )?;

    for (idx, row) in rows.iter().enumerate() {
        let r = (idx + 1) as u32;
        sheet.write_number_with_format(r, 0, (idx + 1) as f64, &c_fmt).map_err(xlsx_err)?;
        sheet.write_string_with_format(r, 1, &row.exam_number, &c_fmt).map_err(xlsx_err)?;
        sheet.write_string_with_format(r, 2, &row.student_name, &c_fmt).map_err(xlsx_err)?;
        sheet.write_string_with_format(r, 3, &row.department_name, &c_fmt).map_err(xlsx_err)?;
        sheet.write_string_with_format(r, 4, &row.bank_code, &c_fmt).map_err(xlsx_err)?;
        sheet.write_string_with_format(r, 5, format!("{}/{}", row.pg_correct, row.pg_wrong), &c_fmt).map_err(xlsx_err)?;
        sheet.write_string_with_format(r, 6, format!("{}/{}", row.pg_complex_correct, row.pg_complex_wrong), &c_fmt).map_err(xlsx_err)?;
        sheet.write_string_with_format(r, 7, format!("{}/{}", row.listening_correct, row.listening_wrong), &c_fmt).map_err(xlsx_err)?;
        sheet.write_string_with_format(r, 8, format!("{}/{}", row.short_answer_correct, row.short_answer_wrong), &c_fmt).map_err(xlsx_err)?;
        sheet.write_string_with_format(r, 9, format!("{}/{}", row.matching_correct, row.matching_wrong), &c_fmt).map_err(xlsx_err)?;
        sheet.write_string_with_format(r, 10, format!("{}/{}", row.ordering_correct, row.ordering_wrong), &c_fmt).map_err(xlsx_err)?;
        sheet.write_string_with_format(r, 11, format!("{}/{}", row.true_false_correct, row.true_false_wrong), &c_fmt).map_err(xlsx_err)?;
        sheet.write_number_with_format(r, 12, row.essay_score, &n_fmt).map_err(xlsx_err)?;
        sheet.write_number_with_format(r, 13, row.argument_score, &n_fmt).map_err(xlsx_err)?;
        sheet.write_number_with_format(r, 14, row.unanswered_count as f64, &c_fmt).map_err(xlsx_err)?;
        sheet.write_number_with_format(r, 15, row.total_score, &n_fmt).map_err(xlsx_err)?;
    }

    wb.save_to_buffer().map_err(xlsx_err)
}

pub fn build_capaian_excel(
    schedule_alias: &str,
    bank_code: &str,
    question_labels: &[String],
    rows: &[CapaianRow],
) -> laravel::Result<Vec<u8>> {
    let mut wb = Workbook::new();
    let sheet = wb.add_worksheet();
    sheet
        .set_name(sanitize_sheet_name(&format!("Capaian-{bank_code}")))
        .map_err(xlsx_err)?;

    let h_fmt = header_format();
    let c_fmt = cell_format();
    let n_fmt = num_format();

    let mut headers: Vec<(&str, f64)> = vec![
        ("No", 6.0),
        ("No Ujian", 18.0),
        ("Nama Peserta", 28.0),
        ("Jurusan", 18.0),
    ];
    for label in question_labels {
        headers.push((label.as_str(), 7.5));
    }
    headers.push(("Total Benar", 13.0));
    headers.push(("Nilai Akhir", 13.0));

    write_headers(sheet, &headers, &h_fmt)?;
    let _ = (schedule_alias, bank_code);

    let mut item_correct_counts = vec![0usize; question_labels.len()];

    for (idx, row) in rows.iter().enumerate() {
        let r = (idx + 1) as u32;
        sheet.write_number_with_format(r, 0, (idx + 1) as f64, &c_fmt).map_err(xlsx_err)?;
        sheet.write_string_with_format(r, 1, &row.exam_number, &c_fmt).map_err(xlsx_err)?;
        sheet.write_string_with_format(r, 2, &row.student_name, &c_fmt).map_err(xlsx_err)?;
        sheet.write_string_with_format(r, 3, &row.department_name, &c_fmt).map_err(xlsx_err)?;

        for (q_idx, mark) in row.item_marks.iter().enumerate() {
            if mark == "1" && q_idx < item_correct_counts.len() {
                item_correct_counts[q_idx] += 1;
            }
            sheet
                .write_string_with_format(r, (4 + q_idx) as u16, mark, &c_fmt)
                .map_err(xlsx_err)?;
        }

        let tail_col = (4 + question_labels.len()) as u16;
        sheet
            .write_number_with_format(r, tail_col, row.total_correct as f64, &c_fmt)
            .map_err(xlsx_err)?;
        sheet
            .write_number_with_format(r, tail_col + 1, row.total_score, &n_fmt)
            .map_err(xlsx_err)?;
    }

    if !rows.is_empty() {
        let summary_row = (rows.len() + 1) as u32;
        sheet
            .write_string_with_format(summary_row, 2, "% Ketuntasan Butir", &h_fmt)
            .map_err(xlsx_err)?;
        for (q_idx, ok_count) in item_correct_counts.iter().enumerate() {
            let pct = (*ok_count as f64 / rows.len() as f64) * 100.0;
            sheet
                .write_number_with_format(summary_row, (4 + q_idx) as u16, (pct * 10.0).round() / 10.0, &n_fmt)
                .map_err(xlsx_err)?;
        }
    }

    wb.save_to_buffer().map_err(xlsx_err)
}

pub fn build_event_ledger_excel(
    event_name: &str,
    columns: &[LedgerColumn],
    rows: &[LedgerStudentRow],
) -> laravel::Result<Vec<u8>> {
    let mut wb = Workbook::new();
    let sheet = wb.add_worksheet();
    sheet
        .set_name(sanitize_sheet_name(&format!("Ledger-{event_name}")))
        .map_err(xlsx_err)?;

    let h_fmt = header_format();
    let c_fmt = cell_format();
    let n_fmt = num_format();

    let mut headers: Vec<(&str, f64)> = vec![
        ("No", 6.0),
        ("No Ujian", 18.0),
        ("Nama Peserta", 28.0),
        ("Jurusan", 18.0),
    ];
    for col in columns {
        headers.push((col.label.as_str(), 18.0));
    }
    headers.push(("Rata-rata", 13.0));

    write_headers(sheet, &headers, &h_fmt)?;

    for (idx, row) in rows.iter().enumerate() {
        let r = (idx + 1) as u32;
        sheet.write_number_with_format(r, 0, (idx + 1) as f64, &c_fmt).map_err(xlsx_err)?;
        sheet.write_string_with_format(r, 1, &row.exam_number, &c_fmt).map_err(xlsx_err)?;
        sheet.write_string_with_format(r, 2, &row.student_name, &c_fmt).map_err(xlsx_err)?;
        sheet.write_string_with_format(r, 3, &row.department_name, &c_fmt).map_err(xlsx_err)?;

        for (c_idx, score_opt) in row.scores.iter().enumerate() {
            let col = (4 + c_idx) as u16;
            if let Some(score) = score_opt {
                sheet.write_number_with_format(r, col, *score, &n_fmt).map_err(xlsx_err)?;
            } else {
                sheet.write_string_with_format(r, col, "-", &c_fmt).map_err(xlsx_err)?;
            }
        }

        let avg_col = (4 + columns.len()) as u16;
        sheet
            .write_number_with_format(r, avg_col, row.average_score, &n_fmt)
            .map_err(xlsx_err)?;
    }

    wb.save_to_buffer().map_err(xlsx_err)
}
