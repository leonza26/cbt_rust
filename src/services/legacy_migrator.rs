use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

use laravel::config::database::ConnectionConfig;
use laravel::crypt;
use laravel::db::{self, DatabaseManager};
use laravel::hash;
use laravel::model::create;
use laravel::str::Uuid;
use regex::Regex;
use serde::Serialize;
use sha2::{Digest, Sha256};

use crate::models::{AuditLog, BankWeights, LegacyMigrationMap, question_layout, question_type};
use crate::services::html_sanitizer::sanitize_question_html;

static RE_LEGACY_MEDIA_URL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"https?://[^/"'\s<>\\]+/storage/public/([^"'\s<>\\]+)"#)
        .expect("valid legacy media regex")
});

#[derive(Clone, Debug)]
pub struct LegacyMigrationOptions {
    pub source_db: String,
    pub sql_file: Option<PathBuf>,
    pub media_source: Option<PathBuf>,
    pub dry_run: bool,
    pub copy_media: bool,
    pub include_results: bool,
    pub detect_rtl: bool,
}

impl Default for LegacyMigrationOptions {
    fn default() -> Self {
        Self {
            source_db: "exo_cbt".to_owned(),
            sql_file: None,
            media_source: None,
            dry_run: false,
            copy_media: false,
            include_results: false,
            detect_rtl: false,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct LegacyMigrationReport {
    pub dry_run: bool,
    pub source_label: String,
    pub school_profiles: usize,
    pub settings: usize,
    pub users: usize,
    pub religions: usize,
    pub departments: usize,
    pub subjects: usize,
    pub groups: usize,
    pub group_members: usize,
    pub students: usize,
    pub media_directories: usize,
    pub media_files: usize,
    pub question_banks: usize,
    pub adaptive_question_banks: usize,
    pub questions: usize,
    pub question_options: usize,
    pub exam_events: usize,
    pub exam_schedules: usize,
    pub schedule_sessions: usize,
    pub student_exams: usize,
    pub student_answers: usize,
    pub essay_grades: usize,
    pub argument_grades: usize,
    pub exam_results: usize,
    pub rewritten_urls_count: usize,
    pub sample_rewritten_urls: Vec<String>,
    pub rtl_detected_count: usize,
    pub copied_media_count: usize,
    pub missing_media_files: Vec<String>,
    pub skipped_existing_count: usize,
}

pub type LegacyRow = HashMap<String, Option<String>>;
pub type LegacyDataset = HashMap<String, Vec<LegacyRow>>;

/// Mengubah seluruh URL gambar/media hardcoded LAN server lama (`http://192.168.x.x/storage/public/...`)
/// menjadi path relatif DiniyahCBT (`/media/...`).
pub fn rewrite_legacy_media_urls(html: &str) -> (String, usize) {
    let mut count = 0usize;
    let unescaped = if html.contains(r"\/storage\/public\/") {
        html.replace(r"\/", "/")
    } else {
        html.to_owned()
    };

    let rewritten = RE_LEGACY_MEDIA_URL.replace_all(&unescaped, |caps: &regex::Captures<'_>| {
        count += 1;
        let tail = caps
            .get(1)
            .map(|m| m.as_str().trim_start_matches('/'))
            .unwrap_or_default();
        format!("/media/{tail}")
    });

    (rewritten.into_owned(), count)
}

/// Mendeteksi konten berbahasa Arab (RTL) berdasarkan dominasi skrip Unicode Arab.
pub fn detect_arabic_rtl(html: &str) -> bool {
    let mut arabic = 0usize;
    let mut latin = 0usize;
    let mut in_tag = false;

    for ch in html.chars() {
        match ch {
            '<' => {
                in_tag = true;
                continue;
            }
            '>' => {
                in_tag = false;
                continue;
            }
            _ if in_tag => continue,
            _ => {}
        }

        let code = ch as u32;
        if (0x0600..=0x06FF).contains(&code)
            || (0x0750..=0x077F).contains(&code)
            || (0xFB50..=0xFDFF).contains(&code)
            || (0xFE70..=0xFEFF).contains(&code)
        {
            arabic += 1;
        } else if ch.is_ascii_alphabetic() {
            latin += 1;
        }
    }

    arabic >= 6 && (latin == 0 || arabic >= latin || arabic * 3 >= (arabic + latin))
}

/// Parser SQL dump MySQL linear untuk mengekstrak seluruh pernyataan `INSERT INTO \`table\` (...) VALUES ...;`.
pub fn parse_sql_dump_tables(sql: &str) -> LegacyDataset {
    let mut dataset: LegacyDataset = HashMap::new();
    let bytes = sql.as_bytes();
    let len = bytes.len();
    let mut i = 0usize;

    while i < len {
        // Lewati whitespace & komentar SQL
        if bytes[i].is_ascii_whitespace() {
            i += 1;
            continue;
        }
        if i + 1 < len && bytes[i] == b'-' && bytes[i + 1] == b'-' {
            while i < len && bytes[i] != b'\n' {
                i += 1;
            }
            continue;
        }
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            i += 2;
            while i + 1 < len && !(bytes[i] == b'*' && bytes[i + 1] == b'/') {
                i += 1;
            }
            i = (i + 2).min(len);
            continue;
        }

        if starts_with_ignore_ascii_case(&bytes[i..], b"INSERT INTO")
            && let Some(next_i) = parse_single_insert(sql, i, &mut dataset)
        {
            i = next_i;
            continue;
        }

        // Lompat ke akhir statement berikutnya
        i = advance_to_statement_end(bytes, i);
    }

    dataset
}

fn starts_with_ignore_ascii_case(haystack: &[u8], needle: &[u8]) -> bool {
    if haystack.len() < needle.len() {
        return false;
    }
    haystack[..needle.len()].eq_ignore_ascii_case(needle)
}

fn advance_to_statement_end(bytes: &[u8], start: usize) -> usize {
    let mut i = start;
    let len = bytes.len();
    let mut in_quote = false;
    let mut escape = false;

    while i < len {
        let b = bytes[i];
        if in_quote {
            if escape {
                escape = false;
            } else if b == b'\\' {
                escape = true;
            } else if b == b'\'' {
                if i + 1 < len && bytes[i + 1] == b'\'' {
                    i += 1;
                } else {
                    in_quote = false;
                }
            }
        } else if b == b'\'' {
            in_quote = true;
        } else if b == b';' {
            return i + 1;
        }
        i += 1;
    }
    len
}

fn skip_ws(bytes: &[u8], mut i: usize) -> usize {
    while i < bytes.len() && bytes[i].is_ascii_whitespace() {
        i += 1;
    }
    i
}

fn read_identifier(sql: &str, bytes: &[u8], start: usize) -> Option<(String, usize)> {
    let i = skip_ws(bytes, start);
    if i >= bytes.len() {
        return None;
    }
    if bytes[i] == b'`' {
        let mut end = i + 1;
        while end < bytes.len() && bytes[end] != b'`' {
            end += 1;
        }
        let name = sql[i + 1..end].to_owned();
        Some((name, (end + 1).min(bytes.len())))
    } else {
        let mut end = i;
        while end < bytes.len() && (bytes[end].is_ascii_alphanumeric() || bytes[end] == b'_') {
            end += 1;
        }
        if end == i {
            None
        } else {
            Some((sql[i..end].to_owned(), end))
        }
    }
}

fn parse_single_insert(sql: &str, start: usize, dataset: &mut LegacyDataset) -> Option<usize> {
    let bytes = sql.as_bytes();
    let mut i = start + "INSERT INTO".len();
    let (table_name, after_table) = read_identifier(sql, bytes, i)?;
    i = skip_ws(bytes, after_table);

    let mut columns = Vec::new();
    if i < bytes.len() && bytes[i] == b'(' {
        i += 1;
        loop {
            i = skip_ws(bytes, i);
            if i >= bytes.len() {
                return None;
            }
            if bytes[i] == b')' {
                i += 1;
                break;
            }
            let (col, next_i) = read_identifier(sql, bytes, i)?;
            columns.push(col);
            i = skip_ws(bytes, next_i);
            if i < bytes.len() && bytes[i] == b',' {
                i += 1;
            }
        }
        i = skip_ws(bytes, i);
    }

    if !starts_with_ignore_ascii_case(&bytes[i..], b"VALUES") {
        return None;
    }
    i += "VALUES".len();

    let rows_entry = dataset.entry(table_name).or_default();

    loop {
        i = skip_ws(bytes, i);
        if i >= bytes.len() {
            return Some(i);
        }
        if bytes[i] == b';' {
            return Some(i + 1);
        }
        if bytes[i] == b',' {
            i += 1;
            continue;
        }
        if bytes[i] != b'(' {
            return Some(advance_to_statement_end(bytes, i));
        }

        i += 1; // Lewati '('
        let mut values: Vec<Option<String>> = Vec::with_capacity(columns.len());
        loop {
            i = skip_ws(bytes, i);
            if i >= bytes.len() {
                return Some(i);
            }
            if bytes[i] == b')' {
                i += 1;
                break;
            }

            let (val, next_i) = parse_sql_value(sql, bytes, i);
            values.push(val);
            i = skip_ws(bytes, next_i);
            if i < bytes.len() && bytes[i] == b',' {
                i += 1;
            }
        }

        if !columns.is_empty() && columns.len() == values.len() {
            let mut row = HashMap::with_capacity(columns.len());
            for (col, val) in columns.iter().zip(values) {
                row.insert(col.clone(), val);
            }
            rows_entry.push(row);
        }
    }
}

fn parse_sql_value(sql: &str, bytes: &[u8], start: usize) -> (Option<String>, usize) {
    let i = skip_ws(bytes, start);
    if i >= bytes.len() {
        return (None, i);
    }

    if bytes[i] == b'\'' {
        let mut pos = i + 1;
        let mut out = String::new();
        while pos < bytes.len() {
            let b = bytes[pos];
            if b == b'\\' && pos + 1 < bytes.len() {
                pos += 1;
                let esc = bytes[pos];
                match esc {
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    b'0' => out.push('\0'),
                    b'\\' => out.push('\\'),
                    b'\'' => out.push('\''),
                    b'"' => out.push('"'),
                    other => out.push(other as char),
                }
                pos += 1;
                continue;
            }
            if b == b'\'' {
                if pos + 1 < bytes.len() && bytes[pos + 1] == b'\'' {
                    out.push('\'');
                    pos += 2;
                    continue;
                }
                return (Some(out), pos + 1);
            }
            // Salin UTF-8 char dengan aman dari slice `sql`
            let ch = sql[pos..].chars().next().unwrap_or('\0');
            out.push(ch);
            pos += ch.len_utf8();
        }
        return (Some(out), bytes.len());
    }

    let mut end = i;
    while end < bytes.len() && bytes[end] != b',' && bytes[end] != b')' {
        end += 1;
    }
    let token = sql[i..end].trim();
    if token.eq_ignore_ascii_case("NULL") {
        (None, end)
    } else {
        (Some(token.to_owned()), end)
    }
}

fn replace_db_name_in_url(base_url: &str, db_name: &str) -> String {
    let (head, query) = match base_url.split_once('?') {
        Some((h, q)) => (h, Some(q)),
        None => (base_url, None),
    };
    let rewritten = if let Some((prefix, _)) = head.rsplit_once('/') {
        format!("{prefix}/{db_name}")
    } else {
        base_url.to_owned()
    };
    match query {
        Some(q) => format!("{rewritten}?{q}"),
        None => rewritten,
    }
}

async fn load_dataset_from_db(
    db_manager: &DatabaseManager,
    source_db: &str,
) -> laravel::Result<LegacyDataset> {
    let base_url = std::env::var("DATABASE_URL")
        .unwrap_or_else(|_| "mysql://root@127.0.0.1:3306/diniyah_cbt".to_owned());
    let src_url = replace_db_name_in_url(&base_url, source_db);
    let conn = db_manager.connect(ConnectionConfig::new(src_url))?;

    let mut ds = LegacyDataset::new();

    macro_rules! fetch_table {
        ($table:literal, $sql:literal, [$($col:literal),+ $(,)?]) => {{
            let rows = db::query!(conn, $sql).select().await.unwrap_or_default();
            let parsed = rows
                .into_iter()
                .map(|r| {
                    let mut map = HashMap::new();
                    $(
                        let val: Option<String> = r.try_get::<Option<String>>($col).ok().flatten();
                        map.insert($col.to_owned(), val);
                    )+
                    map
                })
                .collect::<Vec<_>>();
            ds.insert($table.to_owned(), parsed);
        }};
    }

    fetch_table!(
        "settings",
        "SELECT id, name, type, value, CAST(created_at AS CHAR) AS created_at, CAST(updated_at AS CHAR) AS updated_at FROM settings WHERE deleted_at IS NULL",
        ["id", "name", "type", "value", "created_at", "updated_at"]
    );
    fetch_table!(
        "users",
        "SELECT id, name, email, password, CAST(role AS CHAR) AS role, deleted_by, CAST(deleted_at AS CHAR) AS deleted_at FROM users",
        ["id", "name", "email", "password", "role", "deleted_by", "deleted_at"]
    );
    fetch_table!(
        "agamas",
        "SELECT id, kode, nama FROM agamas",
        ["id", "kode", "nama"]
    );
    fetch_table!(
        "jurusans",
        "SELECT id, kode, nama, deleted_by, CAST(deleted_at AS CHAR) AS deleted_at FROM jurusans",
        ["id", "kode", "nama", "deleted_by", "deleted_at"]
    );
    fetch_table!(
        "matpels",
        "SELECT id, kode_mapel, jurusan_id, agama_id, correctors, nama, deleted_by, CAST(deleted_at AS CHAR) AS deleted_at FROM matpels",
        ["id", "kode_mapel", "jurusan_id", "agama_id", "correctors", "nama", "deleted_by", "deleted_at"]
    );
    fetch_table!(
        "groups",
        "SELECT id, parent_id, name, deleted_by, CAST(deleted_at AS CHAR) AS deleted_at FROM `groups`",
        ["id", "parent_id", "name", "deleted_by", "deleted_at"]
    );
    fetch_table!(
        "group_members",
        "SELECT id, group_id, student_id, deleted_by, CAST(deleted_at AS CHAR) AS deleted_at FROM group_members",
        ["id", "group_id", "student_id", "deleted_by", "deleted_at"]
    );
    fetch_table!(
        "pesertas",
        "SELECT id, CAST(sesi AS CHAR) AS sesi, no_ujian, agama_id, jurusan_id, nama, password, CAST(status AS CHAR) AS status, block_reason, CAST(antiblock AS CHAR) AS antiblock, deleted_by, CAST(deleted_at AS CHAR) AS deleted_at FROM pesertas",
        ["id", "sesi", "no_ujian", "agama_id", "jurusan_id", "nama", "password", "status", "block_reason", "antiblock", "deleted_by", "deleted_at"]
    );
    fetch_table!(
        "directories",
        "SELECT id, name, slug, deleted_by, CAST(deleted_at AS CHAR) AS deleted_at FROM directories",
        ["id", "name", "slug", "deleted_by", "deleted_at"]
    );
    fetch_table!(
        "files",
        "SELECT id, directory_id, dirname, filename, path, exstension, size, deleted_by, CAST(deleted_at AS CHAR) AS deleted_at FROM files",
        ["id", "directory_id", "dirname", "filename", "path", "exstension", "size", "deleted_by", "deleted_at"]
    );
    fetch_table!(
        "banksoals",
        "SELECT id, kode_banksoal, CAST(jumlah_soal AS CHAR) AS jumlah_soal, CAST(jumlah_pilihan AS CHAR) AS jumlah_pilihan, CAST(jumlah_soal_listening AS CHAR) AS jumlah_soal_listening, CAST(jumlah_pilihan_listening AS CHAR) AS jumlah_pilihan_listening, CAST(jumlah_soal_esay AS CHAR) AS jumlah_soal_esay, CAST(jumlah_soal_ganda_kompleks AS CHAR) AS jumlah_soal_ganda_kompleks, CAST(jumlah_isian_singkat AS CHAR) AS jumlah_isian_singkat, CAST(jumlah_menjodohkan AS CHAR) AS jumlah_menjodohkan, CAST(jumlah_mengurutkan AS CHAR) AS jumlah_mengurutkan, CAST(jumlah_benar_salah AS CHAR) AS jumlah_benar_salah, CAST(jumlah_setuju_tidak AS CHAR) AS jumlah_setuju_tidak, CAST(is_locked AS CHAR) AS is_locked, key_lock, lock_by, persen, matpel_id, author, directory_id, deleted_by, CAST(deleted_at AS CHAR) AS deleted_at FROM banksoals",
        ["id", "kode_banksoal", "jumlah_soal", "jumlah_pilihan", "jumlah_soal_listening", "jumlah_pilihan_listening", "jumlah_soal_esay", "jumlah_soal_ganda_kompleks", "jumlah_isian_singkat", "jumlah_menjodohkan", "jumlah_mengurutkan", "jumlah_benar_salah", "jumlah_setuju_tidak", "is_locked", "key_lock", "lock_by", "persen", "matpel_id", "author", "directory_id", "deleted_by", "deleted_at"]
    );
    fetch_table!(
        "banksoal_adaptif",
        "SELECT id, matpel_id, code, name, CAST(max_pg AS CHAR) AS max_pg, deleted_by, CAST(deleted_at AS CHAR) AS deleted_at FROM banksoal_adaptif",
        ["id", "matpel_id", "code", "name", "max_pg", "deleted_by", "deleted_at"]
    );
    fetch_table!(
        "soals",
        "SELECT id, banksoal_id, CAST(tipe_soal AS CHAR) AS tipe_soal, CAST(case_sensitive AS CHAR) AS case_sensitive, pertanyaan, rujukan, audio, direction, analys, CAST(layout AS CHAR) AS layout, deleted_by, CAST(deleted_at AS CHAR) AS deleted_at FROM soals",
        ["id", "banksoal_id", "tipe_soal", "case_sensitive", "pertanyaan", "rujukan", "audio", "direction", "analys", "layout", "deleted_by", "deleted_at"]
    );
    fetch_table!(
        "jawaban_soals",
        "SELECT id, soal_id, text_jawaban, correct, deleted_by, CAST(deleted_at AS CHAR) AS deleted_at FROM jawaban_soals",
        ["id", "soal_id", "text_jawaban", "correct", "deleted_by", "deleted_at"]
    );
    fetch_table!(
        "event_ujians",
        "SELECT id, name, deleted_by, CAST(deleted_at AS CHAR) AS deleted_at FROM event_ujians",
        ["id", "name", "deleted_by", "deleted_at"]
    );
    fetch_table!(
        "jadwals",
        "SELECT id, banksoal_id, group_ids, alias, CAST(tanggal AS CHAR) AS tanggal, CAST(mulai AS CHAR) AS mulai, CAST(lama AS CHAR) AS lama, CAST(min_test AS CHAR) AS min_test, status_ujian, event_id, CAST(sesi AS CHAR) AS sesi, setting, mulai_sesi, CAST(view_result AS CHAR) AS view_result, deleted_by, CAST(deleted_at AS CHAR) AS deleted_at FROM jadwals",
        ["id", "banksoal_id", "group_ids", "alias", "tanggal", "mulai", "lama", "min_test", "status_ujian", "event_id", "sesi", "setting", "mulai_sesi", "view_result", "deleted_by", "deleted_at"]
    );
    fetch_table!(
        "sesi_schedules",
        "SELECT id, jadwal_id, CAST(sesi AS CHAR) AS sesi, peserta_ids FROM sesi_schedules WHERE deleted_at IS NULL",
        ["id", "jadwal_id", "sesi", "peserta_ids"]
    );
    fetch_table!(
        "siswa_ujians",
        "SELECT id, peserta_id, jadwal_id, mulai_ujian, mulai_ujian_shadow, selesai_ujian, CAST(sisa_waktu AS CHAR) AS sisa_waktu, status_ujian, CAST(out_ujian_counter AS CHAR) AS out_ujian_counter FROM siswa_ujians WHERE deleted_at IS NULL",
        ["id", "peserta_id", "jadwal_id", "mulai_ujian", "mulai_ujian_shadow", "selesai_ujian", "sisa_waktu", "status_ujian", "out_ujian_counter"]
    );
    fetch_table!(
        "jawaban_pesertas",
        "SELECT id, banksoal_id, soal_id, peserta_id, jadwal_id, jawab, jawab_complex, menjodohkan, mengurutkan, benar_salah, setuju_tidak, esay, ragu_ragu, iscorrect, CAST(answered AS CHAR) AS answered FROM jawaban_pesertas WHERE deleted_at IS NULL",
        ["id", "banksoal_id", "soal_id", "peserta_id", "jadwal_id", "jawab", "jawab_complex", "menjodohkan", "mengurutkan", "benar_salah", "setuju_tidak", "esay", "ragu_ragu", "iscorrect", "answered"]
    );
    fetch_table!(
        "penilaian_esay",
        "SELECT id, banksoal_id, peserta_id, jawab_id, corrected_by, CAST(point AS CHAR) AS point FROM penilaian_esay WHERE deleted_at IS NULL",
        ["id", "banksoal_id", "peserta_id", "jawab_id", "corrected_by", "point"]
    );
    fetch_table!(
        "penilaian_argument",
        "SELECT id, banksoal_id, peserta_id, jawab_id, corrected_by, CAST(point AS CHAR) AS point FROM penilaian_argument WHERE deleted_at IS NULL",
        ["id", "banksoal_id", "peserta_id", "jawab_id", "corrected_by", "point"]
    );
    fetch_table!(
        "hasil_ujians",
        "SELECT id, banksoal_id, peserta_id, jadwal_id, CAST(jumlah_salah AS CHAR) AS jumlah_salah, CAST(jumlah_benar AS CHAR) AS jumlah_benar, CAST(jumlah_benar_complek AS CHAR) AS jumlah_benar_complek, CAST(jumlah_salah_complek AS CHAR) AS jumlah_salah_complek, CAST(jumlah_benar_listening AS CHAR) AS jumlah_benar_listening, CAST(jumlah_salah_listening AS CHAR) AS jumlah_salah_listening, CAST(jumlah_benar_isian_singkat AS CHAR) AS jumlah_benar_isian_singkat, CAST(jumlah_salah_isian_singkat AS CHAR) AS jumlah_salah_isian_singkat, CAST(jumlah_benar_menjodohkan AS CHAR) AS jumlah_benar_menjodohkan, CAST(jumlah_salah_menjodohkan AS CHAR) AS jumlah_salah_menjodohkan, CAST(jumlah_benar_mengurutkan AS CHAR) AS jumlah_benar_mengurutkan, CAST(jumlah_salah_mengurutkan AS CHAR) AS jumlah_salah_mengurutkan, CAST(jumlah_benar_benar_salah AS CHAR) AS jumlah_benar_benar_salah, CAST(jumlah_salah_benar_salah AS CHAR) AS jumlah_salah_benar_salah, CAST(point_esay AS CHAR) AS point_esay, CAST(point_setuju_tidak AS CHAR) AS point_setuju_tidak, CAST(tidak_diisi AS CHAR) AS tidak_diisi, CAST(hasil AS CHAR) AS hasil FROM hasil_ujians WHERE deleted_at IS NULL",
        ["id", "banksoal_id", "peserta_id", "jadwal_id", "jumlah_salah", "jumlah_benar", "jumlah_benar_complek", "jumlah_salah_complek", "jumlah_benar_listening", "jumlah_salah_listening", "jumlah_benar_isian_singkat", "jumlah_salah_isian_singkat", "jumlah_benar_menjodohkan", "jumlah_salah_menjodohkan", "jumlah_benar_mengurutkan", "jumlah_salah_mengurutkan", "jumlah_benar_benar_salah", "jumlah_salah_benar_salah", "point_esay", "point_setuju_tidak", "tidak_diisi", "hasil"]
    );

    Ok(ds)
}

fn col_str(row: &LegacyRow, key: &str) -> String {
    row.get(key)
        .and_then(|v| v.as_deref())
        .unwrap_or_default()
        .to_owned()
}

fn col_opt(row: &LegacyRow, key: &str) -> Option<String> {
    row.get(key)
        .and_then(|v| v.as_deref())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_owned)
}

fn col_uuid(row: &LegacyRow, key: &str) -> Option<Uuid> {
    col_opt(row, key).and_then(|s| s.parse::<Uuid>().ok())
}

fn col_i32(row: &LegacyRow, key: &str, default: i32) -> i32 {
    col_opt(row, key)
        .and_then(|s| s.parse::<i32>().ok())
        .unwrap_or(default)
}

fn col_f64(row: &LegacyRow, key: &str, default: f64) -> f64 {
    col_opt(row, key)
        .and_then(|s| s.parse::<f64>().ok())
        .unwrap_or(default)
}

fn col_bool(row: &LegacyRow, key: &str) -> bool {
    matches!(
        col_str(row, key).trim().to_ascii_lowercase().as_str(),
        "1" | "true" | "yes" | "y"
    )
}

fn checksum_str(input: &str) -> String {
    let mut h = Sha256::new();
    h.update(input.as_bytes());
    hex::encode(h.finalize())
}

fn infer_mime(ext: &str) -> &'static str {
    match ext.to_ascii_lowercase().as_str() {
        "png" => "image/png",
        "jpg" | "jpeg" => "image/jpeg",
        "gif" => "image/gif",
        "bmp" => "image/bmp",
        "webp" => "image/webp",
        "mp3" => "audio/mpeg",
        "wav" => "audio/wav",
        "ogg" => "audio/ogg",
        "m4a" => "audio/mp4",
        _ => "application/octet-stream",
    }
}

fn normalize_media_relative_path(raw: &str) -> String {
    let cleaned = raw.trim().replace('\\', "/");
    cleaned
        .trim_start_matches('/')
        .trim_start_matches("storage/")
        .trim_start_matches("public/")
        .to_owned()
}

fn normalize_audio_url(raw: Option<String>, rewritten_count: &mut usize, samples: &mut Vec<String>) -> Option<String> {
    let path = raw.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty())?;
    let (rewritten, n) = rewrite_legacy_media_urls(&path);
    if n > 0 {
        *rewritten_count += n;
        if samples.len() < 10 {
            samples.push(format!("{path} -> {rewritten}"));
        }
        return Some(rewritten);
    }
    if rewritten.starts_with("/media/") {
        return Some(rewritten);
    }
    let rel = normalize_media_relative_path(&rewritten);
    Some(format!("/media/{rel}"))
}

fn parse_uuid_array_json(raw: Option<&str>) -> Vec<Uuid> {
    let Some(s) = raw.map(str::trim).filter(|s| !s.is_empty() && *s != "0") else {
        return Vec::new();
    };
    let Ok(val) = serde_json::from_str::<serde_json::Value>(s) else {
        return Vec::new();
    };
    let Some(arr) = val.as_array() else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|item| {
            item.as_str()
                .or_else(|| item.get("id").and_then(|v| v.as_str()))
                .and_then(|id| id.parse::<Uuid>().ok())
        })
        .collect()
}

fn record_sample_rewrites(before: &str, after: &str, samples: &mut Vec<String>) {
    if samples.len() >= 10 || before == after {
        return;
    }
    for cap in RE_LEGACY_MEDIA_URL.captures_iter(before) {
        if samples.len() >= 10 {
            break;
        }
        if let Some(full) = cap.get(0) {
            let tail = cap.get(1).map(|m| m.as_str()).unwrap_or_default();
            samples.push(format!("{} -> /media/{tail}", full.as_str()));
        }
    }
}

pub async fn run_migration_from_dataset(
    dataset: &LegacyDataset,
    options: &LegacyMigrationOptions,
    source_label: String,
) -> laravel::Result<LegacyMigrationReport> {
    let mut report = LegacyMigrationReport {
        dry_run: options.dry_run,
        source_label,
        ..Default::default()
    };

    let existing_maps: HashMap<(String, String), String> = LegacyMigrationMap::all()
        .await
        .unwrap_or_default()
        .into_iter()
        .map(|m| ((m.entity_type, m.legacy_id), m.new_id))
        .collect();
    let mut maps = existing_maps;

    let mut fallback_user_id = db::query!(
        "SELECT id FROM users WHERE deleted_at IS NULL ORDER BY CASE WHEN role = 'admin' THEN 0 ELSE 1 END ASC, created_at ASC LIMIT 1"
    )
    .scalar::<Uuid>()
    .await
    .ok()
    .flatten();

    let mut valid_user_ids: HashSet<Uuid> = db::query!("SELECT id FROM users WHERE deleted_at IS NULL")
        .select()
        .await
        .unwrap_or_default()
        .into_iter()
        .filter_map(|r| r.try_get::<Uuid>("id").ok())
        .collect();

    // 1. Settings & School Profile
    if let Some(rows) = dataset.get("settings") {
        for r in rows {
            let name = col_str(r, "name");
            let val_str = col_str(r, "value");
            if val_str.trim().is_empty() {
                continue;
            }
            if name == "set_sekolah" {
                report.school_profiles += 1;
                if !options.dry_run
                    && let Ok(json_val) = serde_json::from_str::<serde_json::Value>(&val_str)
                {
                    let school_name = json_val
                        .get("nama")
                        .or_else(|| json_val.get("school_name"))
                        .and_then(|v| v.as_str())
                        .unwrap_or("MA Diniyah Puteri Pekanbaru");
                    let addr = json_val.get("alamat").and_then(|v| v.as_str());
                    db::query!(
                        "UPDATE school_profiles SET school_name = {school_name}, address = COALESCE({addr}, address) WHERE is_active = 1"
                    )
                    .update()
                    .await?;
                }
            } else if name == "ujian" {
                report.settings += 1;
                if !options.dry_run
                    && let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&val_str)
                {
                    let existing_row: Option<crate::models::Setting> =
                        crate::models::Setting::first_where(
                            crate::models::Setting::key.eq("legacy_ujian"),
                        )
                        .await?;
                    if existing_row.is_none() {
                        create!(crate::models::Setting {
                            key: "legacy_ujian",
                            group_name: "legacy",
                            value: parsed,
                        })
                        .await?;
                    }
                }
            }
        }
    }

    // 2. Users
    if let Some(rows) = dataset.get("users") {
        for r in rows {
            let Some(id) = col_uuid(r, "id") else {
                continue;
            };
            let key = ("users".to_owned(), id.to_string());
            if let Some(mapped) = maps.get(&key) {
                report.skipped_existing_count += 1;
                if let Ok(uid) = mapped.parse::<Uuid>() {
                    valid_user_ids.insert(uid);
                }
                continue;
            }
            let email = col_str(r, "email").trim().to_ascii_lowercase();
            let name = col_str(r, "name").trim().to_owned();
            if email.is_empty() || name.is_empty() {
                continue;
            }
            let role_raw = col_str(r, "role").trim().to_ascii_lowercase();
            let role = match role_raw.as_str() {
                "admin" => "admin",
                "proktor" => "proktor",
                _ => "guru",
            };
            let pw = col_str(r, "password");
            let deleted_by = col_uuid(r, "deleted_by");
            let deleted_flag = r.get("deleted_at").and_then(|v| v.as_ref()).is_some();

            report.users += 1;
            if !options.dry_run {
                let existing_by_email: Option<Uuid> =
                    db::query!("SELECT id FROM users WHERE email = {email} LIMIT 1")
                        .scalar::<Uuid>()
                        .await?;
                let target_id = if let Some(eid) = existing_by_email {
                    eid
                } else {
                    let del_ts = if deleted_flag { Some(laravel::now()) } else { None };
                    db::query!(
                        "INSERT INTO users (id, name, email, password, role, is_active, deleted_by, deleted_at, created_at, updated_at)
                         VALUES ({id}, {name}, {email}, {pw}, {role}, 1, {deleted_by}, {del_ts}, NOW(), NOW())
                         ON DUPLICATE KEY UPDATE name = VALUES(name)"
                    )
                    .insert()
                    .await?;
                    id
                };
                valid_user_ids.insert(target_id);
                if fallback_user_id.is_none() {
                    fallback_user_id = Some(target_id);
                }
                record_map(&mut maps, "users", &id.to_string(), &target_id.to_string(), None).await?;
            } else {
                valid_user_ids.insert(id);
                if fallback_user_id.is_none() {
                    fallback_user_id = Some(id);
                }
            }
        }
    }

    // Fallback user bila legacy tidak membawa users atau DB kosong
    let effective_author_id = fallback_user_id.unwrap_or_else(Uuid::nil);

    // 3. Religions (`agamas`)
    let mut religion_ids_known: HashSet<Uuid> =
        db::query!("SELECT id FROM religions")
            .select()
            .await
            .unwrap_or_default()
            .into_iter()
            .filter_map(|r| r.try_get::<Uuid>("id").ok())
            .collect();

    if let Some(rows) = dataset.get("agamas") {
        for r in rows {
            let Some(id) = col_uuid(r, "id") else {
                continue;
            };
            let key = ("religions".to_owned(), id.to_string());
            if maps.contains_key(&key) {
                report.skipped_existing_count += 1;
                religion_ids_known.insert(id);
                continue;
            }
            let code = col_str(r, "kode").trim().to_owned();
            let name = col_str(r, "nama").trim().to_owned();
            if code.is_empty() || name.is_empty() {
                continue;
            }
            report.religions += 1;
            if !options.dry_run {
                let target_id = db::query!("SELECT id FROM religions WHERE id = {id} OR code = {code} LIMIT 1")
                    .scalar::<Uuid>()
                    .await?;
                let final_id = if let Some(tid) = target_id {
                    tid
                } else {
                    db::query!(
                        "INSERT INTO religions (id, code, name, created_at, updated_at) VALUES ({id}, {code}, {name}, NOW(), NOW())"
                    )
                    .insert()
                    .await?;
                    id
                };
                religion_ids_known.insert(final_id);
                record_map(&mut maps, "religions", &id.to_string(), &final_id.to_string(), None).await?;
            } else {
                religion_ids_known.insert(id);
            }
        }
    }

    // 4. Departments (`jurusans`)
    let mut dept_ids_known: HashSet<Uuid> =
        db::query!("SELECT id FROM departments")
            .select()
            .await
            .unwrap_or_default()
            .into_iter()
            .filter_map(|r| r.try_get::<Uuid>("id").ok())
            .collect();

    if let Some(rows) = dataset.get("jurusans") {
        for r in rows {
            let Some(id) = col_uuid(r, "id") else {
                continue;
            };
            let key = ("departments".to_owned(), id.to_string());
            if maps.contains_key(&key) {
                report.skipped_existing_count += 1;
                dept_ids_known.insert(id);
                continue;
            }
            let code = col_str(r, "kode").trim().to_owned();
            let name = col_str(r, "nama").trim().to_owned();
            if code.is_empty() || name.is_empty() {
                continue;
            }
            let deleted_by = col_uuid(r, "deleted_by");
            let deleted_flag = r.get("deleted_at").and_then(|v| v.as_ref()).is_some();
            report.departments += 1;
            if !options.dry_run {
                let existing = db::query!("SELECT id FROM departments WHERE id = {id} OR code = {code} LIMIT 1")
                    .scalar::<Uuid>()
                    .await?;
                let final_id = if let Some(tid) = existing {
                    tid
                } else {
                    let del_ts = if deleted_flag { Some(laravel::now()) } else { None };
                    db::query!(
                        "INSERT INTO departments (id, code, name, deleted_by, deleted_at, created_at, updated_at) VALUES ({id}, {code}, {name}, {deleted_by}, {del_ts}, NOW(), NOW())"
                    )
                    .insert()
                    .await?;
                    id
                };
                dept_ids_known.insert(final_id);
                record_map(&mut maps, "departments", &id.to_string(), &final_id.to_string(), None).await?;
            } else {
                dept_ids_known.insert(id);
            }
        }
    }

    // 5. Subjects (`matpels`)
    if let Some(rows) = dataset.get("matpels") {
        for r in rows {
            let Some(id) = col_uuid(r, "id") else {
                continue;
            };
            let key = ("subjects".to_owned(), id.to_string());
            if maps.contains_key(&key) {
                report.skipped_existing_count += 1;
                continue;
            }
            let code = col_str(r, "kode_mapel").trim().to_owned();
            let name = col_str(r, "nama").trim().to_owned();
            if code.is_empty() || name.is_empty() {
                continue;
            }
            let rel_id = col_uuid(r, "agama_id").and_then(|rid| {
                maps.get(&("religions".to_owned(), rid.to_string()))
                    .and_then(|s| s.parse::<Uuid>().ok())
                    .or(Some(rid))
            }).filter(|rid| religion_ids_known.contains(rid));

            let dept_ids: Vec<Uuid> = parse_uuid_array_json(col_opt(r, "jurusan_id").as_deref())
                .into_iter()
                .filter_map(|did| {
                    maps.get(&("departments".to_owned(), did.to_string()))
                        .and_then(|s| s.parse::<Uuid>().ok())
                        .or(Some(did))
                })
                .filter(|did| dept_ids_known.contains(did))
                .collect();
            let all_departments = dept_ids.is_empty();
            let corrector_ids: Vec<Uuid> = parse_uuid_array_json(col_opt(r, "correctors").as_deref())
                .into_iter()
                .filter(|uid| valid_user_ids.contains(uid))
                .collect();

            let deleted_by = col_uuid(r, "deleted_by");
            let deleted_flag = r.get("deleted_at").and_then(|v| v.as_ref()).is_some();

            report.subjects += 1;
            if !options.dry_run {
                let del_ts = if deleted_flag { Some(laravel::now()) } else { None };
                db::query!(
                    "INSERT INTO subjects (id, code, name, all_departments, religion_id, deleted_by, deleted_at, created_at, updated_at)
                     VALUES ({id}, {code}, {name}, {all_departments}, {rel_id}, {deleted_by}, {del_ts}, NOW(), NOW())
                     ON DUPLICATE KEY UPDATE name = VALUES(name)"
                )
                .insert()
                .await?;

                for did in dept_ids {
                    db::query!(
                        "INSERT IGNORE INTO subject_departments (subject_id, department_id) VALUES ({id}, {did})"
                    )
                    .insert()
                    .await?;
                }
                for uid in corrector_ids {
                    db::query!(
                        "INSERT IGNORE INTO subject_correctors (subject_id, user_id) VALUES ({id}, {uid})"
                    )
                    .insert()
                    .await?;
                }
                record_map(&mut maps, "subjects", &id.to_string(), &id.to_string(), None).await?;
            }
        }
    }

    // 6. Groups & Group Members
    if let Some(rows) = dataset.get("groups") {
        let mut pending_parents = Vec::new();
        for r in rows {
            let Some(id) = col_uuid(r, "id") else {
                continue;
            };
            let key = ("groups".to_owned(), id.to_string());
            if maps.contains_key(&key) {
                report.skipped_existing_count += 1;
                continue;
            }
            let name = col_str(r, "name").trim().to_owned();
            if name.is_empty() {
                continue;
            }
            let parent_id = col_uuid(r, "parent_id");
            let deleted_by = col_uuid(r, "deleted_by");
            let deleted_flag = r.get("deleted_at").and_then(|v| v.as_ref()).is_some();
            report.groups += 1;

            if !options.dry_run {
                let del_ts = if deleted_flag { Some(laravel::now()) } else { None };
                let none_parent: Option<Uuid> = None;
                db::query!(
                    "INSERT INTO `groups` (id, parent_id, name, deleted_by, deleted_at, created_at, updated_at)
                     VALUES ({id}, {none_parent}, {name}, {deleted_by}, {del_ts}, NOW(), NOW())
                     ON DUPLICATE KEY UPDATE name = VALUES(name)"
                )
                .insert()
                .await?;
                if let Some(pid) = parent_id {
                    pending_parents.push((id, pid));
                }
                record_map(&mut maps, "groups", &id.to_string(), &id.to_string(), None).await?;
            }
        }
        if !options.dry_run {
            for (gid, pid) in pending_parents {
                let _ = db::query!("UPDATE `groups` SET parent_id = {pid} WHERE id = {gid}")
                    .update()
                    .await;
            }
        }
    }

    // 7. Students (`pesertas`) — hash password & encrypt card password
    let mut student_ids_known: HashSet<Uuid> =
        db::query!("SELECT id FROM students")
            .select()
            .await
            .unwrap_or_default()
            .into_iter()
            .filter_map(|r| r.try_get::<Uuid>("id").ok())
            .collect();

    if let Some(rows) = dataset.get("pesertas") {
        let fallback_rel = religion_ids_known.iter().next().copied();
        let fallback_dept = dept_ids_known.iter().next().copied();
        for r in rows {
            let Some(id) = col_uuid(r, "id") else {
                continue;
            };
            let key = ("students".to_owned(), id.to_string());
            if let Some(mapped) = maps.get(&key) {
                report.skipped_existing_count += 1;
                if let Ok(sid) = mapped.parse::<Uuid>() {
                    student_ids_known.insert(sid);
                }
                continue;
            }
            let exam_number = col_str(r, "no_ujian").trim().to_owned();
            let name = col_str(r, "nama").trim().to_owned();
            if exam_number.is_empty() || name.is_empty() {
                continue;
            }

            let raw_rel = col_uuid(r, "agama_id").and_then(|rid| {
                maps.get(&("religions".to_owned(), rid.to_string()))
                    .and_then(|s| s.parse::<Uuid>().ok())
                    .or(Some(rid))
            });
            let Some(religion_id) = raw_rel.filter(|x| religion_ids_known.contains(x)).or(fallback_rel) else {
                continue;
            };

            let raw_dept = col_uuid(r, "jurusan_id").and_then(|did| {
                maps.get(&("departments".to_owned(), did.to_string()))
                    .and_then(|s| s.parse::<Uuid>().ok())
                    .or(Some(did))
            });
            let Some(department_id) = raw_dept.filter(|x| dept_ids_known.contains(x)).or(fallback_dept) else {
                continue;
            };

            let session_number = col_i32(r, "sesi", 1).max(1);
            let status = if col_i32(r, "status", 1) == 1 {
                "active"
            } else {
                "suspended"
            };
            let block_reason = col_opt(r, "block_reason");
            let antiblock = col_bool(r, "antiblock");
            let plain_pw = col_opt(r, "password").unwrap_or_else(|| "123456".to_owned());
            let deleted_by = col_uuid(r, "deleted_by");
            let deleted_flag = r.get("deleted_at").and_then(|v| v.as_ref()).is_some();

            report.students += 1;
            if !options.dry_run {
                let existing = db::query!(
                    "SELECT id FROM students WHERE id = {id} OR exam_number = {exam_number} LIMIT 1"
                )
                .scalar::<Uuid>()
                .await?;

                let target_id = if let Some(eid) = existing {
                    eid
                } else {
                    let pw_hash = hash::make(&plain_pw).await?;
                    let pw_hash_str = pw_hash.as_str().to_owned();
                    let card_enc = crypt::encrypt_string(&plain_pw)?;
                    let del_ts = if deleted_flag { Some(laravel::now()) } else { None };
                    let null_token: Option<String> = None;

                    db::query!(
                        "INSERT INTO students (id, exam_number, name, session_number, religion_id, department_id, password_hash, card_password_encrypted, session_token_hash, status, block_reason, antiblock, deleted_by, deleted_at, created_at, updated_at)
                         VALUES ({id}, {exam_number}, {name}, {session_number}, {religion_id}, {department_id}, {pw_hash_str}, {card_enc}, {null_token}, {status}, {block_reason}, {antiblock}, {deleted_by}, {del_ts}, NOW(), NOW())"
                    )
                    .insert()
                    .await?;
                    id
                };
                student_ids_known.insert(target_id);
                record_map(&mut maps, "students", &id.to_string(), &target_id.to_string(), None).await?;
            } else {
                student_ids_known.insert(id);
            }
        }
    }

    if let Some(rows) = dataset.get("group_members") {
        for r in rows {
            let Some(id) = col_uuid(r, "id") else {
                continue;
            };
            let key = ("group_members".to_owned(), id.to_string());
            if maps.contains_key(&key) {
                report.skipped_existing_count += 1;
                continue;
            }
            let (Some(gid), Some(sid)) = (col_uuid(r, "group_id"), col_uuid(r, "student_id")) else {
                continue;
            };
            let target_sid = maps
                .get(&("students".to_owned(), sid.to_string()))
                .and_then(|s| s.parse::<Uuid>().ok())
                .unwrap_or(sid);
            if !student_ids_known.contains(&target_sid) {
                continue;
            }
            report.group_members += 1;
            if !options.dry_run {
                let deleted_by = col_uuid(r, "deleted_by");
                let del_ts = r
                    .get("deleted_at")
                    .and_then(|v| v.as_ref())
                    .map(|_| laravel::now());
                db::query!(
                    "INSERT INTO group_members (id, group_id, student_id, deleted_by, deleted_at, created_at, updated_at)
                     VALUES ({id}, {gid}, {target_sid}, {deleted_by}, {del_ts}, NOW(), NOW())
                     ON DUPLICATE KEY UPDATE group_id = VALUES(group_id)"
                )
                .insert()
                .await?;
                record_map(&mut maps, "group_members", &id.to_string(), &id.to_string(), None).await?;
            }
        }
    }

    // 8. Media Directories & Files
    let mut known_dir_ids: HashSet<Uuid> =
        db::query!("SELECT id FROM media_directories")
            .select()
            .await
            .unwrap_or_default()
            .into_iter()
            .filter_map(|r| r.try_get::<Uuid>("id").ok())
            .collect();

    if let Some(rows) = dataset.get("directories") {
        for r in rows {
            let Some(id) = col_uuid(r, "id") else {
                continue;
            };
            let key = ("media_directories".to_owned(), id.to_string());
            if let Some(mapped) = maps.get(&key) {
                report.skipped_existing_count += 1;
                if let Ok(did) = mapped.parse::<Uuid>() {
                    known_dir_ids.insert(did);
                }
                continue;
            }
            let name = col_str(r, "name").trim().to_owned();
            let slug = col_str(r, "slug").trim().to_owned();
            if name.is_empty() || slug.is_empty() {
                continue;
            }
            let deleted_by = col_uuid(r, "deleted_by");
            let deleted_flag = r.get("deleted_at").and_then(|v| v.as_ref()).is_some();
            report.media_directories += 1;
            if !options.dry_run {
                let existing = db::query!("SELECT id FROM media_directories WHERE id = {id} OR slug = {slug} LIMIT 1")
                    .scalar::<Uuid>()
                    .await?;
                let target_id = if let Some(eid) = existing {
                    eid
                } else {
                    let del_ts = if deleted_flag { Some(laravel::now()) } else { None };
                    db::query!(
                        "INSERT INTO media_directories (id, name, slug, created_by, deleted_by, deleted_at, created_at, updated_at)
                         VALUES ({id}, {name}, {slug}, {effective_author_id}, {deleted_by}, {del_ts}, NOW(), NOW())"
                    )
                    .insert()
                    .await?;
                    id
                };
                known_dir_ids.insert(target_id);
                record_map(
                    &mut maps,
                    "media_directories",
                    &id.to_string(),
                    &target_id.to_string(),
                    None,
                )
                .await?;
            } else {
                known_dir_ids.insert(id);
            }
        }
    }

    if let Some(rows) = dataset.get("files") {
        for r in rows {
            let Some(id) = col_uuid(r, "id") else {
                continue;
            };
            let key = ("media_files".to_owned(), id.to_string());
            if maps.contains_key(&key) {
                report.skipped_existing_count += 1;
                continue;
            }
            let Some(orig_dir) = col_uuid(r, "directory_id") else {
                continue;
            };
            let dir_id = maps
                .get(&("media_directories".to_owned(), orig_dir.to_string()))
                .and_then(|s| s.parse::<Uuid>().ok())
                .unwrap_or(orig_dir);
            if !known_dir_ids.contains(&dir_id) {
                continue;
            }
            let filename = col_str(r, "filename");
            let raw_path = col_str(r, "path");
            let rel_path = normalize_media_relative_path(&raw_path);
            let ext = col_str(r, "exstension").trim().to_ascii_lowercase();
            let mime = infer_mime(&ext);
            let size_bytes = col_str(r, "size").trim().parse::<i64>().unwrap_or(0);
            let deleted_by = col_uuid(r, "deleted_by");
            let deleted_flag = r.get("deleted_at").and_then(|v| v.as_ref()).is_some();

            report.media_files += 1;
            if options.copy_media
                && let Some(src_root) = &options.media_source
            {
                let candidates = [
                    src_root.join(&rel_path),
                    src_root.join("public").join(&rel_path),
                    src_root.join("storage").join("app").join("public").join(&rel_path),
                    src_root.join("public").join("storage").join("public").join(&rel_path),
                ];
                if let Some(found) = candidates.into_iter().find(|p| p.is_file()) {
                    if !options.dry_run {
                        let dest = Path::new("storage/app/media").join(&rel_path);
                        if let Some(parent) = dest.parent() {
                            let _ = std::fs::create_dir_all(parent);
                        }
                        if std::fs::copy(&found, &dest).is_ok() {
                            report.copied_media_count += 1;
                        }
                    } else {
                        report.copied_media_count += 1;
                    }
                } else if report.missing_media_files.len() < 30 {
                    report.missing_media_files.push(rel_path.clone());
                }
            }

            if !options.dry_run {
                let del_ts = if deleted_flag { Some(laravel::now()) } else { None };
                db::query!(
                    "INSERT INTO media_files (id, directory_id, filename, relative_path, mime_type, extension, size_bytes, deleted_by, deleted_at, created_at, updated_at)
                     VALUES ({id}, {dir_id}, {filename}, {rel_path}, {mime}, {ext}, {size_bytes}, {deleted_by}, {del_ts}, NOW(), NOW())
                     ON DUPLICATE KEY UPDATE relative_path = VALUES(relative_path)"
                )
                .insert()
                .await?;
                record_map(&mut maps, "media_files", &id.to_string(), &id.to_string(), None).await?;
            }
        }
    }

    // 9. Question Banks & Adaptive Banks
    let fallback_dir_id = known_dir_ids.iter().next().copied();
    if let Some(rows) = dataset.get("banksoals") {
        for r in rows {
            let Some(id) = col_uuid(r, "id") else {
                continue;
            };
            let key = ("question_banks".to_owned(), id.to_string());
            if maps.contains_key(&key) {
                report.skipped_existing_count += 1;
                continue;
            }
            let Some(subject_id) = col_uuid(r, "matpel_id") else {
                continue;
            };
            let orig_dir = col_uuid(r, "directory_id");
            let mapped_dir = orig_dir.and_then(|did| {
                maps.get(&("media_directories".to_owned(), did.to_string()))
                    .and_then(|s| s.parse::<Uuid>().ok())
                    .or(Some(did))
            });
            let Some(directory_id) = mapped_dir.filter(|x| known_dir_ids.contains(x)).or(fallback_dir_id) else {
                continue;
            };

            let raw_author = col_uuid(r, "author").and_then(|uid| {
                maps.get(&("users".to_owned(), uid.to_string()))
                    .and_then(|s| s.parse::<Uuid>().ok())
                    .or(Some(uid))
            });
            let author_id = raw_author
                .filter(|u| valid_user_ids.contains(u))
                .unwrap_or(effective_author_id);

            let locked_by = col_uuid(r, "lock_by").filter(|u| valid_user_ids.contains(u));
            let weights: BankWeights = col_opt(r, "persen")
                .and_then(|p| serde_json::from_str::<serde_json::Value>(&p).ok())
                .map(|v| BankWeights::from_value(&v))
                .unwrap_or_default();
            let weights_str = serde_json::to_string(&weights)?;
            let code = col_str(r, "kode_banksoal").trim().to_owned();
            let quota_pg = col_i32(r, "jumlah_soal", 0);
            let option_count_pg = col_i32(r, "jumlah_pilihan", 4).clamp(2, 5) as i8;
            let quota_listening = col_i32(r, "jumlah_soal_listening", 0);
            let option_count_listening = col_i32(r, "jumlah_pilihan_listening", 4).clamp(2, 5) as i8;
            let quota_essay = col_i32(r, "jumlah_soal_esay", 0);
            let quota_pg_complex = col_i32(r, "jumlah_soal_ganda_kompleks", 0);
            let quota_short_answer = col_i32(r, "jumlah_isian_singkat", 0);
            let quota_matching = col_i32(r, "jumlah_menjodohkan", 0);
            let quota_ordering = col_i32(r, "jumlah_mengurutkan", 0);
            let quota_true_false = col_i32(r, "jumlah_benar_salah", 0);
            let quota_agree_disagree = col_i32(r, "jumlah_setuju_tidak", 0);
            let is_locked = col_bool(r, "is_locked");
            let lock_key = col_opt(r, "key_lock");
            let deleted_by = col_uuid(r, "deleted_by");
            let deleted_flag = r.get("deleted_at").and_then(|v| v.as_ref()).is_some();

            report.question_banks += 1;
            if !options.dry_run {
                let del_ts = if deleted_flag { Some(laravel::now()) } else { None };
                db::query!(
                    "INSERT INTO question_banks (id, code, subject_id, author_id, directory_id, quota_pg, option_count_pg, quota_listening, option_count_listening, quota_essay, quota_pg_complex, quota_short_answer, quota_matching, quota_ordering, quota_true_false, quota_agree_disagree, weights_json, is_locked, lock_key, locked_by, deleted_by, deleted_at, created_at, updated_at)
                     VALUES ({id}, {code}, {subject_id}, {author_id}, {directory_id}, {quota_pg}, {option_count_pg}, {quota_listening}, {option_count_listening}, {quota_essay}, {quota_pg_complex}, {quota_short_answer}, {quota_matching}, {quota_ordering}, {quota_true_false}, {quota_agree_disagree}, {weights_str}, {is_locked}, {lock_key}, {locked_by}, {deleted_by}, {del_ts}, NOW(), NOW())
                     ON DUPLICATE KEY UPDATE code = VALUES(code)"
                )
                .insert()
                .await?;
                record_map(&mut maps, "question_banks", &id.to_string(), &id.to_string(), None).await?;
            }
        }
    }

    if let Some(rows) = dataset.get("banksoal_adaptif") {
        for r in rows {
            let Some(id) = col_uuid(r, "id") else {
                continue;
            };
            let key = ("adaptive_question_banks".to_owned(), id.to_string());
            if maps.contains_key(&key) {
                report.skipped_existing_count += 1;
                continue;
            }
            let Some(subject_id) = col_uuid(r, "matpel_id") else {
                continue;
            };
            let code = col_str(r, "code");
            let name = col_str(r, "name");
            let max_pg = col_i32(r, "max_pg", 40);
            report.adaptive_question_banks += 1;
            if !options.dry_run {
                let deleted_by = col_uuid(r, "deleted_by");
                let del_ts = r.get("deleted_at").and_then(|v| v.as_ref()).map(|_| laravel::now());
                db::query!(
                    "INSERT INTO adaptive_question_banks (id, subject_id, code, name, max_pg, deleted_by, deleted_at, created_at, updated_at)
                     VALUES ({id}, {subject_id}, {code}, {name}, {max_pg}, {deleted_by}, {del_ts}, NOW(), NOW())
                     ON DUPLICATE KEY UPDATE name = VALUES(name)"
                )
                .insert()
                .await?;
                record_map(
                    &mut maps,
                    "adaptive_question_banks",
                    &id.to_string(),
                    &id.to_string(),
                    None,
                )
                .await?;
            }
        }
    }

    // 10. Questions (`soals`) & Options (`jawaban_soals`)
    let mut question_types_by_id: HashMap<Uuid, i8> = HashMap::new();
    if let Some(rows) = dataset.get("soals") {
        for r in rows {
            let Some(id) = col_uuid(r, "id") else {
                continue;
            };
            let qtype = col_i32(r, "tipe_soal", 1).clamp(1, 9) as i8;
            question_types_by_id.insert(id, qtype);

            let key = ("questions".to_owned(), id.to_string());
            if maps.contains_key(&key) {
                report.skipped_existing_count += 1;
                continue;
            }
            let Some(bank_id) = col_uuid(r, "banksoal_id") else {
                continue;
            };
            let layout = col_i32(r, "layout", 1) as i8;
            let layout = if question_layout::is_valid(layout) {
                layout
            } else {
                question_layout::STANDARD
            };
            let case_sensitive = col_bool(r, "case_sensitive");

            let raw_prompt = col_str(r, "pertanyaan");
            let (rw_prompt, n1) = rewrite_legacy_media_urls(&raw_prompt);
            report.rewritten_urls_count += n1;
            record_sample_rewrites(&raw_prompt, &rw_prompt, &mut report.sample_rewritten_urls);
            let prompt_html = sanitize_question_html(&rw_prompt);

            let reference_html = col_opt(r, "rujukan").map(|raw_ref| {
                let (rw_ref, n2) = rewrite_legacy_media_urls(&raw_ref);
                report.rewritten_urls_count += n2;
                record_sample_rewrites(&raw_ref, &rw_ref, &mut report.sample_rewritten_urls);
                sanitize_question_html(&rw_ref)
            });

            let audio_path = normalize_audio_url(
                col_opt(r, "audio"),
                &mut report.rewritten_urls_count,
                &mut report.sample_rewritten_urls,
            );
            let dir_raw = col_opt(r, "direction");
            let is_rtl = dir_raw
                .as_deref()
                .is_some_and(|d| d.eq_ignore_ascii_case("rtl"))
                || (options.detect_rtl && detect_arabic_rtl(&prompt_html));
            if is_rtl {
                report.rtl_detected_count += 1;
            }
            let direction = if is_rtl {
                Some("rtl".to_owned())
            } else {
                dir_raw.or_else(|| Some("ltr".to_owned()))
            };
            let analysis_json = col_opt(r, "analys");
            let deleted_by = col_uuid(r, "deleted_by");
            let deleted_flag = r.get("deleted_at").and_then(|v| v.as_ref()).is_some();

            report.questions += 1;
            if !options.dry_run {
                let del_ts = if deleted_flag { Some(laravel::now()) } else { None };
                db::query!(
                    "INSERT INTO questions (id, question_bank_id, question_type, layout, case_sensitive, is_rtl, prompt_html, reference_html, audio_path, max_audio_plays, direction, analysis_json, deleted_by, deleted_at, created_at, updated_at)
                     VALUES ({id}, {bank_id}, {qtype}, {layout}, {case_sensitive}, {is_rtl}, {prompt_html}, {reference_html}, {audio_path}, 2, {direction}, {analysis_json}, {deleted_by}, {del_ts}, NOW(), NOW())
                     ON DUPLICATE KEY UPDATE prompt_html = VALUES(prompt_html)"
                )
                .insert()
                .await?;
                record_map(
                    &mut maps,
                    "questions",
                    &id.to_string(),
                    &id.to_string(),
                    Some(checksum_str(&prompt_html)),
                )
                .await?;
            }
        }
    }

    if let Some(rows) = dataset.get("jawaban_soals") {
        let mut sort_counters: HashMap<Uuid, i32> = HashMap::new();
        for r in rows {
            let Some(id) = col_uuid(r, "id") else {
                continue;
            };
            let key = ("question_options".to_owned(), id.to_string());
            if maps.contains_key(&key) {
                report.skipped_existing_count += 1;
                continue;
            }
            let Some(question_id) = col_uuid(r, "soal_id") else {
                continue;
            };
            let raw_opt = col_str(r, "text_jawaban");
            let (rw_opt, n) = rewrite_legacy_media_urls(&raw_opt);
            report.rewritten_urls_count += n;
            record_sample_rewrites(&raw_opt, &rw_opt, &mut report.sample_rewritten_urls);
            let option_html = sanitize_question_html(&rw_opt);
            let is_correct = col_bool(r, "correct");
            let sort_entry = sort_counters.entry(question_id).or_insert(0);
            let sort_order = *sort_entry;
            *sort_entry += 1;

            let qtype = question_types_by_id
                .get(&question_id)
                .copied()
                .unwrap_or(question_type::PG);
            let meta_json = if qtype == question_type::ORDERING {
                Some(serde_json::json!({ "correct_order": sort_order }).to_string())
            } else {
                None
            };

            let deleted_by = col_uuid(r, "deleted_by");
            let deleted_flag = r.get("deleted_at").and_then(|v| v.as_ref()).is_some();

            report.question_options += 1;
            if !options.dry_run {
                let del_ts = if deleted_flag { Some(laravel::now()) } else { None };
                db::query!(
                    "INSERT INTO question_options (id, question_id, sort_order, option_html, is_correct, meta_json, deleted_by, deleted_at, created_at, updated_at)
                     VALUES ({id}, {question_id}, {sort_order}, {option_html}, {is_correct}, {meta_json}, {deleted_by}, {del_ts}, NOW(), NOW())
                     ON DUPLICATE KEY UPDATE option_html = VALUES(option_html)"
                )
                .insert()
                .await?;
                record_map(
                    &mut maps,
                    "question_options",
                    &id.to_string(),
                    &id.to_string(),
                    None,
                )
                .await?;
            }
        }
    }

    // 11. Exam Events, Schedules, Sessions
    if let Some(rows) = dataset.get("event_ujians") {
        for r in rows {
            let Some(id) = col_uuid(r, "id") else {
                continue;
            };
            let key = ("exam_events".to_owned(), id.to_string());
            if maps.contains_key(&key) {
                report.skipped_existing_count += 1;
                continue;
            }
            let name = col_str(r, "name");
            if name.trim().is_empty() {
                continue;
            }
            let deleted_by = col_uuid(r, "deleted_by");
            let deleted_flag = r.get("deleted_at").and_then(|v| v.as_ref()).is_some();
            report.exam_events += 1;
            if !options.dry_run {
                let del_ts = if deleted_flag { Some(laravel::now()) } else { None };
                db::query!(
                    "INSERT INTO exam_events (id, name, deleted_by, deleted_at, created_at, updated_at)
                     VALUES ({id}, {name}, {deleted_by}, {del_ts}, NOW(), NOW())
                     ON DUPLICATE KEY UPDATE name = VALUES(name)"
                )
                .insert()
                .await?;
                record_map(&mut maps, "exam_events", &id.to_string(), &id.to_string(), None).await?;
            }
        }
    }

    if let Some(rows) = dataset.get("jadwals") {
        for r in rows {
            let Some(id) = col_uuid(r, "id") else {
                continue;
            };
            let key = ("exam_schedules".to_owned(), id.to_string());
            if maps.contains_key(&key) {
                report.skipped_existing_count += 1;
                continue;
            }
            let alias = col_str(r, "alias");
            let event_id = col_uuid(r, "event_id");
            let exam_date = col_opt(r, "tanggal").unwrap_or_else(|| "2026-01-01".to_owned());
            let start_time = col_opt(r, "mulai").unwrap_or_else(|| "07:30:00".to_owned());
            let duration_seconds = col_i32(r, "lama", 5400).max(60);
            let min_test_minutes = col_i32(r, "min_test", 0).max(0);
            let status = match col_str(r, "status_ujian").trim() {
                "1" => "active",
                "2" => "finished",
                _ => "inactive",
            };
            let active_session = col_i32(r, "sesi", 1).clamp(1, 10) as i8;
            let view_result = col_bool(r, "view_result");

            let setting_val = col_opt(r, "setting")
                .and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok())
                .unwrap_or_else(|| serde_json::json!({}));
            let shuffle_questions = setting_val
                .get("acak_soal")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let shuffle_options = setting_val
                .get("acak_opsi")
                .and_then(|v| v.as_bool())
                .unwrap_or(true);
            let require_token = setting_val
                .get("token")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            let qtype_order = setting_val.get("list").map(|v| v.to_string());

            let bank_ids = parse_uuid_array_json(col_opt(r, "banksoal_id").as_deref());
            let group_ids = parse_uuid_array_json(col_opt(r, "group_ids").as_deref());
            let deleted_by = col_uuid(r, "deleted_by");
            let deleted_flag = r.get("deleted_at").and_then(|v| v.as_ref()).is_some();

            report.exam_schedules += 1;
            if !options.dry_run {
                let del_ts = if deleted_flag { Some(laravel::now()) } else { None };
                db::query!(
                    "INSERT INTO exam_schedules (id, alias, event_id, exam_date, start_time, duration_seconds, min_test_minutes, status, active_session, view_result, shuffle_questions, shuffle_options, require_token, max_tab_leaves, seb_required, question_type_order, deleted_by, deleted_at, created_at, updated_at)
                     VALUES ({id}, {alias}, {event_id}, {exam_date}, {start_time}, {duration_seconds}, {min_test_minutes}, {status}, {active_session}, {view_result}, {shuffle_questions}, {shuffle_options}, {require_token}, 3, 0, {qtype_order}, {deleted_by}, {del_ts}, NOW(), NOW())
                     ON DUPLICATE KEY UPDATE alias = VALUES(alias)"
                )
                .insert()
                .await?;

                for bid in bank_ids {
                    let _ = db::query!(
                        "INSERT IGNORE INTO schedule_question_banks (schedule_id, question_bank_id) VALUES ({id}, {bid})"
                    )
                    .insert()
                    .await;
                }
                for gid in group_ids {
                    let _ = db::query!(
                        "INSERT IGNORE INTO schedule_groups (schedule_id, group_id) VALUES ({id}, {gid})"
                    )
                    .insert()
                    .await;
                }
                record_map(&mut maps, "exam_schedules", &id.to_string(), &id.to_string(), None).await?;
            }
        }
    }

    if let Some(rows) = dataset.get("sesi_schedules") {
        for r in rows {
            let Some(sched_id) = col_uuid(r, "jadwal_id") else {
                continue;
            };
            let sesi = col_i32(r, "sesi", 1).clamp(1, 10) as i8;
            let p_ids = parse_uuid_array_json(col_opt(r, "peserta_ids").as_deref());
            for pid in p_ids {
                let target_sid = maps
                    .get(&("students".to_owned(), pid.to_string()))
                    .and_then(|s| s.parse::<Uuid>().ok())
                    .unwrap_or(pid);
                if !student_ids_known.contains(&target_sid) {
                    continue;
                }
                report.schedule_sessions += 1;
                if !options.dry_run {
                    let _ = db::query!(
                        "INSERT INTO schedule_session_students (schedule_id, session_number, student_id)
                         VALUES ({sched_id}, {sesi}, {target_sid})
                         ON DUPLICATE KEY UPDATE session_number = VALUES(session_number)"
                    )
                    .insert()
                    .await;
                }
            }
        }
    }

    // 12. Opsional --include-results: siswa_ujians, jawaban_pesertas, penilaian_esay, penilaian_argument, hasil_ujians
    if options.include_results {
        let mut exam_pair_to_id: HashMap<(Uuid, Uuid), Uuid> = HashMap::new();

        if let Some(rows) = dataset.get("siswa_ujians") {
            for r in rows {
                let Some(id) = col_uuid(r, "id") else {
                    continue;
                };
                let (Some(raw_sid), Some(sched_id)) = (col_uuid(r, "peserta_id"), col_uuid(r, "jadwal_id")) else {
                    continue;
                };
                let sid = maps
                    .get(&("students".to_owned(), raw_sid.to_string()))
                    .and_then(|s| s.parse::<Uuid>().ok())
                    .unwrap_or(raw_sid);
                exam_pair_to_id.insert((sid, sched_id), id);

                let key = ("student_exams".to_owned(), id.to_string());
                if maps.contains_key(&key) {
                    report.skipped_existing_count += 1;
                    continue;
                }
                if !student_ids_known.contains(&sid) {
                    continue;
                }
                let sisa_waktu = col_i32(r, "sisa_waktu", 0).max(0);
                let out_counter = col_i32(r, "out_ujian_counter", 0).max(0);
                let status = match col_str(r, "status_ujian").trim() {
                    "1" | "selesai" | "finished" => "finished",
                    "0" | "progress" | "aktif" => "progress",
                    _ => "finished",
                };
                report.student_exams += 1;
                if !options.dry_run {
                    db::query!(
                        "INSERT INTO student_exams (id, student_id, schedule_id, remaining_seconds, extra_minutes, status, tab_leave_count, created_at, updated_at)
                         VALUES ({id}, {sid}, {sched_id}, {sisa_waktu}, 0, {status}, {out_counter}, NOW(), NOW())
                         ON DUPLICATE KEY UPDATE status = VALUES(status)"
                    )
                    .insert()
                    .await?;
                    record_map(&mut maps, "student_exams", &id.to_string(), &id.to_string(), None).await?;
                }
            }
        }

        if let Some(rows) = dataset.get("jawaban_pesertas") {
            let mut order_counters: HashMap<Uuid, i32> = HashMap::new();
            for r in rows {
                let Some(id) = col_uuid(r, "id") else {
                    continue;
                };
                let key = ("student_answers".to_owned(), id.to_string());
                if maps.contains_key(&key) {
                    report.skipped_existing_count += 1;
                    continue;
                }
                let (Some(bank_id), Some(q_id), Some(raw_sid), Some(sched_id)) = (
                    col_uuid(r, "banksoal_id"),
                    col_uuid(r, "soal_id"),
                    col_uuid(r, "peserta_id"),
                    col_uuid(r, "jadwal_id"),
                ) else {
                    continue;
                };
                let sid = maps
                    .get(&("students".to_owned(), raw_sid.to_string()))
                    .and_then(|s| s.parse::<Uuid>().ok())
                    .unwrap_or(raw_sid);
                let Some(&se_id) = exam_pair_to_id.get(&(sid, sched_id)) else {
                    continue;
                };

                let qtype = question_types_by_id
                    .get(&q_id)
                    .copied()
                    .unwrap_or(question_type::PG);
                let payload = build_legacy_answer_payload(qtype, r);
                let is_doubtful = col_bool(r, "ragu_ragu");
                let is_correct = col_bool(r, "iscorrect");
                let is_answered = col_bool(r, "answered");
                let ord_entry = order_counters.entry(se_id).or_insert(0);
                let display_order = *ord_entry;
                *ord_entry += 1;

                report.student_answers += 1;
                if !options.dry_run {
                    db::query!(
                        "INSERT INTO student_answers (id, student_exam_id, question_bank_id, question_id, student_id, schedule_id, display_order, answer_payload, is_doubtful, is_correct, is_answered, audio_play_count, created_at, updated_at)
                         VALUES ({id}, {se_id}, {bank_id}, {q_id}, {sid}, {sched_id}, {display_order}, {payload}, {is_doubtful}, {is_correct}, {is_answered}, 0, NOW(), NOW())
                         ON DUPLICATE KEY UPDATE answer_payload = VALUES(answer_payload)"
                    )
                    .insert()
                    .await?;
                    record_map(&mut maps, "student_answers", &id.to_string(), &id.to_string(), None).await?;
                }
            }
        }

        if let Some(rows) = dataset.get("penilaian_esay") {
            for r in rows {
                let Some(id) = col_uuid(r, "id") else {
                    continue;
                };
                let key = ("essay_grades".to_owned(), id.to_string());
                if maps.contains_key(&key) {
                    report.skipped_existing_count += 1;
                    continue;
                }
                let (Some(bank_id), Some(raw_sid), Some(ans_id)) = (
                    col_uuid(r, "banksoal_id"),
                    col_uuid(r, "peserta_id"),
                    col_uuid(r, "jawab_id"),
                ) else {
                    continue;
                };
                let sid = maps
                    .get(&("students".to_owned(), raw_sid.to_string()))
                    .and_then(|s| s.parse::<Uuid>().ok())
                    .unwrap_or(raw_sid);
                let corrector = col_uuid(r, "corrected_by")
                    .filter(|u| valid_user_ids.contains(u))
                    .unwrap_or(effective_author_id);
                let point = col_f64(r, "point", 0.0);
                report.essay_grades += 1;
                if !options.dry_run {
                    let _ = db::query!(
                        "INSERT INTO essay_grades (id, question_bank_id, student_id, student_answer_id, corrected_by, point, created_at, updated_at)
                         VALUES ({id}, {bank_id}, {sid}, {ans_id}, {corrector}, {point}, NOW(), NOW())
                         ON DUPLICATE KEY UPDATE point = VALUES(point)"
                    )
                    .insert()
                    .await;
                    record_map(&mut maps, "essay_grades", &id.to_string(), &id.to_string(), None).await?;
                }
            }
        }

        if let Some(rows) = dataset.get("penilaian_argument") {
            for r in rows {
                let Some(id) = col_uuid(r, "id") else {
                    continue;
                };
                let key = ("argument_grades".to_owned(), id.to_string());
                if maps.contains_key(&key) {
                    report.skipped_existing_count += 1;
                    continue;
                }
                let (Some(bank_id), Some(raw_sid), Some(ans_id)) = (
                    col_uuid(r, "banksoal_id"),
                    col_uuid(r, "peserta_id"),
                    col_uuid(r, "jawab_id"),
                ) else {
                    continue;
                };
                let sid = maps
                    .get(&("students".to_owned(), raw_sid.to_string()))
                    .and_then(|s| s.parse::<Uuid>().ok())
                    .unwrap_or(raw_sid);
                let corrector = col_uuid(r, "corrected_by")
                    .filter(|u| valid_user_ids.contains(u))
                    .unwrap_or(effective_author_id);
                let point = col_f64(r, "point", 0.0);
                report.argument_grades += 1;
                if !options.dry_run {
                    let _ = db::query!(
                        "INSERT INTO argument_grades (id, question_bank_id, student_id, student_answer_id, corrected_by, point, created_at, updated_at)
                         VALUES ({id}, {bank_id}, {sid}, {ans_id}, {corrector}, {point}, NOW(), NOW())
                         ON DUPLICATE KEY UPDATE point = VALUES(point)"
                    )
                    .insert()
                    .await;
                    record_map(&mut maps, "argument_grades", &id.to_string(), &id.to_string(), None).await?;
                }
            }
        }

        if let Some(rows) = dataset.get("hasil_ujians") {
            for r in rows {
                let Some(id) = col_uuid(r, "id") else {
                    continue;
                };
                let key = ("exam_results".to_owned(), id.to_string());
                if maps.contains_key(&key) {
                    report.skipped_existing_count += 1;
                    continue;
                }
                let (Some(bank_id), Some(raw_sid), Some(sched_id)) = (
                    col_uuid(r, "banksoal_id"),
                    col_uuid(r, "peserta_id"),
                    col_uuid(r, "jadwal_id"),
                ) else {
                    continue;
                };
                let sid = maps
                    .get(&("students".to_owned(), raw_sid.to_string()))
                    .and_then(|s| s.parse::<Uuid>().ok())
                    .unwrap_or(raw_sid);
                let Some(&se_id) = exam_pair_to_id.get(&(sid, sched_id)) else {
                    continue;
                };

                let pg_correct = col_i32(r, "jumlah_benar", 0);
                let pg_wrong = col_i32(r, "jumlah_salah", 0);
                let pg_complex_correct = col_i32(r, "jumlah_benar_complek", 0);
                let pg_complex_wrong = col_i32(r, "jumlah_salah_complek", 0);
                let listening_correct = col_i32(r, "jumlah_benar_listening", 0);
                let listening_wrong = col_i32(r, "jumlah_salah_listening", 0);
                let short_correct = col_i32(r, "jumlah_benar_isian_singkat", 0);
                let short_wrong = col_i32(r, "jumlah_salah_isian_singkat", 0);
                let matching_correct = col_i32(r, "jumlah_benar_menjodohkan", 0);
                let matching_wrong = col_i32(r, "jumlah_salah_menjodohkan", 0);
                let ordering_correct = col_i32(r, "jumlah_benar_mengurutkan", 0);
                let ordering_wrong = col_i32(r, "jumlah_salah_mengurutkan", 0);
                let tf_correct = col_i32(r, "jumlah_benar_benar_salah", 0);
                let tf_wrong = col_i32(r, "jumlah_salah_benar_salah", 0);
                let essay_score = col_f64(r, "point_esay", 0.0);
                let argument_score = col_f64(r, "point_setuju_tidak", 0.0);
                let unanswered = col_i32(r, "tidak_diisi", 0);
                let total_score = col_f64(r, "hasil", 0.0);

                report.exam_results += 1;
                if !options.dry_run {
                    let _ = db::query!(
                        "INSERT INTO exam_results (id, student_exam_id, question_bank_id, student_id, schedule_id, pg_correct, pg_wrong, pg_complex_correct, pg_complex_wrong, listening_correct, listening_wrong, short_answer_correct, short_answer_wrong, matching_correct, matching_wrong, ordering_correct, ordering_wrong, true_false_correct, true_false_wrong, essay_score, argument_score, unanswered_count, total_score, created_at, updated_at)
                         VALUES ({id}, {se_id}, {bank_id}, {sid}, {sched_id}, {pg_correct}, {pg_wrong}, {pg_complex_correct}, {pg_complex_wrong}, {listening_correct}, {listening_wrong}, {short_correct}, {short_wrong}, {matching_correct}, {matching_wrong}, {ordering_correct}, {ordering_wrong}, {tf_correct}, {tf_wrong}, {essay_score}, {argument_score}, {unanswered}, {total_score}, NOW(), NOW())
                         ON DUPLICATE KEY UPDATE total_score = VALUES(total_score)"
                    )
                    .insert()
                    .await;
                    record_map(&mut maps, "exam_results", &id.to_string(), &id.to_string(), None).await?;
                }
            }
        }
    }

    if !options.dry_run {
        let _ = AuditLog::record(
            None,
            "system",
            "legacy.migrate",
            "legacy_migration_maps",
            None,
            Some(serde_json::to_value(&report).unwrap_or_default()),
            None,
        )
        .await;
    }

    Ok(report)
}

fn build_legacy_answer_payload(qtype: i8, row: &LegacyRow) -> Option<String> {
    match qtype {
        question_type::PG | question_type::LISTENING | question_type::TRUE_FALSE => {
            let opt = col_opt(row, "jawab").filter(|s| s != "0")?;
            Some(serde_json::json!({ "option_id": opt }).to_string())
        }
        question_type::PG_COMPLEX => {
            let raw = col_opt(row, "jawab_complex")?;
            let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
            Some(serde_json::json!({ "option_ids": val }).to_string())
        }
        question_type::MATCHING => {
            let raw = col_opt(row, "menjodohkan")?;
            let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
            Some(serde_json::json!({ "pairs": val }).to_string())
        }
        question_type::ORDERING => {
            let raw = col_opt(row, "mengurutkan")?;
            let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
            Some(serde_json::json!({ "order": val }).to_string())
        }
        question_type::SHORT_ANSWER => {
            let text = col_opt(row, "esay").or_else(|| col_opt(row, "jawab").filter(|s| s != "0"))?;
            Some(serde_json::json!({ "text": text }).to_string())
        }
        question_type::AGREE_DISAGREE => {
            let opt = col_opt(row, "jawab").filter(|s| s != "0");
            let arg = col_opt(row, "setuju_tidak").or_else(|| col_opt(row, "esay"));
            if opt.is_none() && arg.is_none() {
                None
            } else {
                Some(serde_json::json!({ "option_id": opt, "argument": arg.unwrap_or_default() }).to_string())
            }
        }
        question_type::ESSAY => {
            let text = col_opt(row, "esay")?;
            Some(serde_json::json!({ "text": text }).to_string())
        }
        _ => None,
    }
}

async fn record_map(
    maps: &mut HashMap<(String, String), String>,
    entity_type: &str,
    legacy_id: &str,
    new_id: &str,
    checksum: Option<String>,
) -> laravel::Result<()> {
    create!(LegacyMigrationMap {
        entity_type,
        legacy_id,
        new_id,
        checksum,
    })
    .await?;
    maps.insert(
        (entity_type.to_owned(), legacy_id.to_owned()),
        new_id.to_owned(),
    );
    Ok(())
}

pub async fn run_migration(
    db_manager: &DatabaseManager,
    options: &LegacyMigrationOptions,
) -> laravel::Result<LegacyMigrationReport> {
    let (dataset, label) = if let Some(path) = &options.sql_file {
        let content = std::fs::read_to_string(path).map_err(|err| {
            laravel::Error::msg(format!("Gagal membaca file SQL {}: {err}", path.display()))
        })?;
        (
            parse_sql_dump_tables(&content),
            format!("sql:{}", path.display()),
        )
    } else {
        (
            load_dataset_from_db(db_manager, &options.source_db).await?,
            format!("mysql:{}", options.source_db),
        )
    };

    run_migration_from_dataset(&dataset, options, label).await
}
