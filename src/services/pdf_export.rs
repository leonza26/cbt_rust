use std::fmt::Write as _;

use crate::models::{ExamEvent, ExamSchedule, SchoolProfile};

#[derive(Clone, Debug)]
pub struct SchoolLetterhead {
    pub school_name: String,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub headmaster_name: Option<String>,
    pub headmaster_nip: Option<String>,
    pub letterhead_line_1: Option<String>,
    pub letterhead_line_2: Option<String>,
    pub active_academic_year: String,
}

impl Default for SchoolLetterhead {
    fn default() -> Self {
        Self {
            school_name: "MA Diniyah Puteri Pekanbaru".to_owned(),
            address: None,
            phone: None,
            headmaster_name: None,
            headmaster_nip: None,
            letterhead_line_1: Some("YAYASAN PENDIDIKAN ISLAM DINIYAH PUTERI".to_owned()),
            letterhead_line_2: Some("MADRASAH ALIYAH DINIYAH PUTERI PEKANBARU".to_owned()),
            active_academic_year: "2026/2027".to_owned(),
        }
    }
}

impl From<&SchoolProfile> for SchoolLetterhead {
    fn from(p: &SchoolProfile) -> Self {
        Self {
            school_name: p.school_name.clone(),
            address: p.address.clone(),
            phone: p.phone.clone(),
            headmaster_name: p.headmaster_name.clone(),
            headmaster_nip: p.headmaster_nip.clone(),
            letterhead_line_1: p.letterhead_line_1.clone(),
            letterhead_line_2: p.letterhead_line_2.clone(),
            active_academic_year: p.active_academic_year.clone(),
        }
    }
}

#[derive(Clone, Debug)]
pub struct AbsensiRow {
    pub exam_number: String,
    pub student_name: String,
    pub department_name: String,
    pub status_label: String,
    pub started_label: String,
}

#[derive(Clone, Debug)]
pub struct BeritaAcaraScheduleRow {
    pub alias: String,
    pub exam_date: String,
    pub registered_count: usize,
    pub finished_count: usize,
    pub blocked_count: usize,
    pub average_score: f64,
}

const PAGE_W: f64 = 595.0;
const PAGE_H: f64 = 842.0;
const MARGIN_L: f64 = 40.0;
const MARGIN_R: f64 = 555.0;

struct PdfBuilder {
    pages: Vec<String>,
    current: String,
    cursor_y: f64,
}

impl PdfBuilder {
    fn new() -> Self {
        Self {
            pages: Vec::new(),
            current: String::new(),
            cursor_y: PAGE_H - 42.0,
        }
    }

    fn start_new_page(&mut self) {
        if !self.current.is_empty() {
            self.pages.push(std::mem::take(&mut self.current));
        }
        self.cursor_y = PAGE_H - 42.0;
    }

    fn ensure_space(&mut self, height: f64) -> bool {
        if self.cursor_y - height < 52.0 {
            self.start_new_page();
            true
        } else {
            false
        }
    }

    fn escape_pdf_text(raw: &str) -> String {
        let mut out = String::with_capacity(raw.len());
        for ch in raw.chars() {
            let ascii = match ch {
                '\\' => "\\\\".to_owned(),
                '(' => "\\(".to_owned(),
                ')' => "\\)".to_owned(),
                '\n' | '\r' | '\t' => " ".to_owned(),
                c if (0x20..=0x7E).contains(&(c as u32)) => c.to_string(),
                '–' | '—' => "-".to_owned(),
                '“' | '”' => "\"".to_owned(),
                '’' | '‘' => "'".to_owned(),
                _ => " ".to_owned(),
            };
            out.push_str(&ascii);
        }
        out
    }

    fn text(&mut self, x: f64, y: f64, size: f64, bold: bool, content: &str) {
        let font = if bold { "F2" } else { "F1" };
        let escaped = Self::escape_pdf_text(content);
        let _ = writeln!(
            self.current,
            "BT /{font} {size:.1} Tf 0 0 0 rg {x:.1} {y:.1} Td ({escaped}) Tj ET"
        );
    }

    fn text_rgb(&mut self, x: f64, y: f64, size: f64, bold: bool, rgb: (f64, f64, f64), content: &str) {
        let font = if bold { "F2" } else { "F1" };
        let escaped = Self::escape_pdf_text(content);
        let _ = writeln!(
            self.current,
            "BT /{font} {size:.1} Tf {:.3} {:.3} {:.3} rg {x:.1} {y:.1} Td ({escaped}) Tj ET",
            rgb.0, rgb.1, rgb.2
        );
    }

    fn line(&mut self, x1: f64, y1: f64, x2: f64, y2: f64, width: f64, rgb: (f64, f64, f64)) {
        let _ = writeln!(
            self.current,
            "{width:.2} w {:.3} {:.3} {:.3} RG {x1:.1} {y1:.1} m {x2:.1} {y2:.1} l S",
            rgb.0, rgb.1, rgb.2
        );
    }

    fn fill_rect(&mut self, x: f64, y: f64, w: f64, h: f64, rgb: (f64, f64, f64)) {
        let _ = writeln!(
            self.current,
            "{:.3} {:.3} {:.3} rg {x:.1} {y:.1} {w:.1} {h:.1} re f",
            rgb.0, rgb.1, rgb.2
        );
    }

    fn draw_letterhead(&mut self, school: &SchoolLetterhead) {
        let line1 = school
            .letterhead_line_1
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or("YAYASAN PENDIDIKAN ISLAM");
        let line2 = school
            .letterhead_line_2
            .as_deref()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(&school.school_name);

        self.text_rgb(MARGIN_L, self.cursor_y, 10.0, true, (0.32, 0.38, 0.33), line1);
        self.cursor_y -= 15.0;
        self.text(MARGIN_L, self.cursor_y, 13.0, true, line2);
        self.cursor_y -= 13.0;

        let addr = school.address.as_deref().unwrap_or("Alamat Lembaga");
        let phone = school.phone.as_deref().unwrap_or("-");
        let sub = format!(
            "{} | Telp: {} | Tahun Ajaran {}",
            truncate(addr, 55),
            phone,
            school.active_academic_year
        );
        self.text_rgb(MARGIN_L, self.cursor_y, 8.5, false, (0.35, 0.40, 0.36), &sub);
        self.cursor_y -= 8.0;

        // Garis kop ganda Hijau Diniyah (#54A042)
        self.line(MARGIN_L, self.cursor_y, MARGIN_R, self.cursor_y, 1.8, (0.329, 0.627, 0.259));
        self.cursor_y -= 3.0;
        self.line(MARGIN_L, self.cursor_y, MARGIN_R, self.cursor_y, 0.6, (0.329, 0.627, 0.259));
        self.cursor_y -= 18.0;
    }

    fn finish(mut self) -> Vec<u8> {
        if !self.current.is_empty() {
            self.pages.push(std::mem::take(&mut self.current));
        }
        if self.pages.is_empty() {
            self.pages.push(String::new());
        }

        // Object layout:
        // 1: Catalog
        // 2: Pages
        // 3: Font F1 Helvetica
        // 4: Font F2 Helvetica-Bold
        // Then per page (i = 0..n): page_obj = 5 + i*2, content_obj = 6 + i*2
        let mut objects: Vec<String> = Vec::with_capacity(4 + self.pages.len() * 2);

        let page_refs: Vec<String> = (0..self.pages.len())
            .map(|i| format!("{} 0 R", 5 + i * 2))
            .collect();

        objects.push("<< /Type /Catalog /Pages 2 0 R >>".to_owned());
        objects.push(format!(
            "<< /Type /Pages /Kids [{}] /Count {} >>",
            page_refs.join(" "),
            self.pages.len()
        ));
        objects.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>".to_owned());
        objects.push("<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold >>".to_owned());

        for (i, stream) in self.pages.iter().enumerate() {
            let content_id = 6 + i * 2;
            objects.push(format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 {PAGE_W:.0} {PAGE_H:.0}] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {content_id} 0 R >>"
            ));
            objects.push(format!(
                "<< /Length {} >>\nstream\n{stream}endstream",
                stream.len()
            ));
        }

        let mut pdf = String::from("%PDF-1.4\n");
        let mut offsets = vec![0usize; objects.len() + 1];

        for (idx, body) in objects.iter().enumerate() {
            let obj_num = idx + 1;
            offsets[obj_num] = pdf.len();
            let _ = writeln!(pdf, "{obj_num} 0 obj\n{body}\nendobj");
        }

        let xref_offset = pdf.len();
        let _ = writeln!(pdf, "xref");
        let _ = writeln!(pdf, "0 {}", objects.len() + 1);
        let _ = writeln!(pdf, "0000000000 65535 f ");
        for off in offsets.iter().skip(1) {
            let _ = writeln!(pdf, "{off:010} 00000 n ");
        }

        let _ = writeln!(
            pdf,
            "trailer\n<< /Size {} /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF",
            objects.len() + 1
        );

        pdf.into_bytes()
    }
}

fn truncate(raw: &str, max_chars: usize) -> String {
    let clean: String = raw.split_whitespace().collect::<Vec<_>>().join(" ");
    let count = clean.chars().count();
    if count <= max_chars {
        clean
    } else {
        let mut s: String = clean.chars().take(max_chars.saturating_sub(3)).collect();
        s.push_str("...");
        s
    }
}

pub fn build_absensi_pdf(
    school: &SchoolLetterhead,
    schedule: &ExamSchedule,
    session_label: &str,
    rows: &[AbsensiRow],
) -> Vec<u8> {
    let mut pdf = PdfBuilder::new();
    pdf.draw_letterhead(school);

    pdf.text(MARGIN_L, pdf.cursor_y, 12.0, true, "DAFTAR HADIR PESERTA UJIAN CBT");
    pdf.cursor_y -= 16.0;
    pdf.text(
        MARGIN_L,
        pdf.cursor_y,
        9.5,
        false,
        &format!(
            "Jadwal: {}   |   Tanggal: {}   |   Jam: {}   |   {}",
            schedule.alias, schedule.exam_date, schedule.start_time, session_label
        ),
    );
    pdf.cursor_y -= 16.0;

    let draw_table_header = |p: &mut PdfBuilder| {
        p.fill_rect(MARGIN_L, p.cursor_y - 4.0, MARGIN_R - MARGIN_L, 18.0, (0.329, 0.627, 0.259));
        p.text_rgb(MARGIN_L + 4.0, p.cursor_y + 1.0, 8.5, true, (1.0, 1.0, 1.0), "No");
        p.text_rgb(MARGIN_L + 30.0, p.cursor_y + 1.0, 8.5, true, (1.0, 1.0, 1.0), "No. Ujian");
        p.text_rgb(MARGIN_L + 125.0, p.cursor_y + 1.0, 8.5, true, (1.0, 1.0, 1.0), "Nama Peserta");
        p.text_rgb(MARGIN_L + 295.0, p.cursor_y + 1.0, 8.5, true, (1.0, 1.0, 1.0), "Jurusan");
        p.text_rgb(MARGIN_L + 375.0, p.cursor_y + 1.0, 8.5, true, (1.0, 1.0, 1.0), "Status");
        p.text_rgb(MARGIN_L + 445.0, p.cursor_y + 1.0, 8.5, true, (1.0, 1.0, 1.0), "Paraf");
        p.cursor_y -= 20.0;
    };

    draw_table_header(&mut pdf);

    for (idx, row) in rows.iter().enumerate() {
        if pdf.ensure_space(20.0) {
            draw_table_header(&mut pdf);
        }

        if idx % 2 == 1 {
            pdf.fill_rect(MARGIN_L, pdf.cursor_y - 4.0, MARGIN_R - MARGIN_L, 16.0, (0.96, 0.97, 0.96));
        }
        pdf.text(MARGIN_L + 4.0, pdf.cursor_y, 8.5, false, &(idx + 1).to_string());
        pdf.text(MARGIN_L + 30.0, pdf.cursor_y, 8.5, false, &truncate(&row.exam_number, 16));
        pdf.text(MARGIN_L + 125.0, pdf.cursor_y, 8.5, false, &truncate(&row.student_name, 30));
        pdf.text(MARGIN_L + 295.0, pdf.cursor_y, 8.5, false, &truncate(&row.department_name, 14));
        pdf.text(MARGIN_L + 375.0, pdf.cursor_y, 8.5, false, &truncate(&row.status_label, 12));
        pdf.text(MARGIN_L + 445.0, pdf.cursor_y, 8.5, false, &format!("{}. .........", idx + 1));
        pdf.line(MARGIN_L, pdf.cursor_y - 4.0, MARGIN_R, pdf.cursor_y - 4.0, 0.3, (0.85, 0.88, 0.85));
        pdf.cursor_y -= 17.0;
    }

    pdf.ensure_space(80.0);
    pdf.cursor_y -= 16.0;
    pdf.text(MARGIN_L, pdf.cursor_y, 9.0, false, &format!("Total Peserta Tercatat: {} orang", rows.len()));
    pdf.cursor_y -= 24.0;

    pdf.text(MARGIN_L + 20.0, pdf.cursor_y, 9.0, false, "Pengawas / Proktor Ruangan,");
    pdf.text(MARGIN_R - 180.0, pdf.cursor_y, 9.0, false, "Mengetahui, Kepala Lembaga");
    pdf.cursor_y -= 42.0;

    let headmaster = school.headmaster_name.as_deref().unwrap_or("(...................................)");
    let nip = school.headmaster_nip.as_deref().unwrap_or("-");
    pdf.text(MARGIN_L + 20.0, pdf.cursor_y, 9.0, true, "(...................................)");
    pdf.text(MARGIN_R - 180.0, pdf.cursor_y, 9.0, true, headmaster);
    pdf.cursor_y -= 12.0;
    pdf.text(MARGIN_R - 180.0, pdf.cursor_y, 8.0, false, &format!("NIP/NIY: {nip}"));

    pdf.finish()
}

pub fn build_berita_acara_pdf(
    school: &SchoolLetterhead,
    event: &ExamEvent,
    schedules: &[BeritaAcaraScheduleRow],
) -> Vec<u8> {
    let mut pdf = PdfBuilder::new();
    pdf.draw_letterhead(school);

    pdf.text(MARGIN_L, pdf.cursor_y, 12.0, true, "BERITA ACARA PELAKSANAAN UJIAN CBT");
    pdf.cursor_y -= 16.0;
    pdf.text(MARGIN_L, pdf.cursor_y, 9.5, true, &format!("Event Ujian: {}", event.name));
    pdf.cursor_y -= 14.0;
    pdf.text(
        MARGIN_L,
        pdf.cursor_y,
        9.0,
        false,
        &format!(
            "Pada penyelenggaraan ujian berbasis komputer di {}, berikut rekapitulasi pelaksanaan:",
            school.school_name
        ),
    );
    pdf.cursor_y -= 18.0;

    let draw_header = |p: &mut PdfBuilder| {
        p.fill_rect(MARGIN_L, p.cursor_y - 4.0, MARGIN_R - MARGIN_L, 18.0, (0.329, 0.627, 0.259));
        p.text_rgb(MARGIN_L + 4.0, p.cursor_y + 1.0, 8.5, true, (1.0, 1.0, 1.0), "No");
        p.text_rgb(MARGIN_L + 28.0, p.cursor_y + 1.0, 8.5, true, (1.0, 1.0, 1.0), "Jadwal Ujian");
        p.text_rgb(MARGIN_L + 205.0, p.cursor_y + 1.0, 8.5, true, (1.0, 1.0, 1.0), "Tanggal");
        p.text_rgb(MARGIN_L + 280.0, p.cursor_y + 1.0, 8.5, true, (1.0, 1.0, 1.0), "Peserta");
        p.text_rgb(MARGIN_L + 340.0, p.cursor_y + 1.0, 8.5, true, (1.0, 1.0, 1.0), "Selesai");
        p.text_rgb(MARGIN_L + 400.0, p.cursor_y + 1.0, 8.5, true, (1.0, 1.0, 1.0), "Blokir");
        p.text_rgb(MARGIN_L + 455.0, p.cursor_y + 1.0, 8.5, true, (1.0, 1.0, 1.0), "Rata-rata");
        p.cursor_y -= 20.0;
    };

    draw_header(&mut pdf);

    for (idx, item) in schedules.iter().enumerate() {
        if pdf.ensure_space(20.0) {
            draw_header(&mut pdf);
        }
        pdf.text(MARGIN_L + 4.0, pdf.cursor_y, 8.5, false, &(idx + 1).to_string());
        pdf.text(MARGIN_L + 28.0, pdf.cursor_y, 8.5, false, &truncate(&item.alias, 32));
        pdf.text(MARGIN_L + 205.0, pdf.cursor_y, 8.5, false, &item.exam_date);
        pdf.text(MARGIN_L + 280.0, pdf.cursor_y, 8.5, false, &item.registered_count.to_string());
        pdf.text(MARGIN_L + 340.0, pdf.cursor_y, 8.5, false, &item.finished_count.to_string());
        pdf.text(MARGIN_L + 400.0, pdf.cursor_y, 8.5, false, &item.blocked_count.to_string());
        pdf.text(MARGIN_L + 455.0, pdf.cursor_y, 8.5, false, &format!("{:.2}", item.average_score));
        pdf.line(MARGIN_L, pdf.cursor_y - 4.0, MARGIN_R, pdf.cursor_y - 4.0, 0.3, (0.85, 0.88, 0.85));
        pdf.cursor_y -= 17.0;
    }

    pdf.ensure_space(95.0);
    pdf.cursor_y -= 18.0;
    pdf.text(
        MARGIN_L,
        pdf.cursor_y,
        9.0,
        false,
        "Demikian berita acara ini dibuat dengan sebenar-benarnya untuk dipergunakan sebagaimana mestinya.",
    );
    pdf.cursor_y -= 26.0;

    pdf.text(MARGIN_L + 20.0, pdf.cursor_y, 9.0, false, "Koordinator Proktor / Panitia,");
    pdf.text(MARGIN_R - 180.0, pdf.cursor_y, 9.0, false, "Kepala Lembaga,");
    pdf.cursor_y -= 42.0;

    let headmaster = school.headmaster_name.as_deref().unwrap_or("(...................................)");
    let nip = school.headmaster_nip.as_deref().unwrap_or("-");
    pdf.text(MARGIN_L + 20.0, pdf.cursor_y, 9.0, true, "(...................................)");
    pdf.text(MARGIN_R - 180.0, pdf.cursor_y, 9.0, true, headmaster);
    pdf.cursor_y -= 12.0;
    pdf.text(MARGIN_R - 180.0, pdf.cursor_y, 8.0, false, &format!("NIP/NIY: {nip}"));

    pdf.finish()
}
