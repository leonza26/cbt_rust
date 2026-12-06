use std::collections::HashMap;
use std::io::{Cursor, Read};
use std::sync::LazyLock;

use laravel::model::create;
use laravel::storage;
use laravel::str;
use quick_xml::Reader;
use quick_xml::events::Event;
use regex::Regex;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use zip::ZipArchive;

use crate::models::{MediaDirectory, MediaFile, question_layout, question_type};
use crate::services::excel::read_sheet_rows;
use crate::services::html_sanitizer::sanitize_question_html;
use crate::services::media::encode_image_to_webp;

static RE_LEGACY_START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\s*S\s*:\s*\d+\s*\)").expect("valid regex"));
static RE_LEGACY_OPT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\s*([A-E])\s*:\s*\)").expect("valid regex"));
static RE_ALT_START: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*\d+\s*[.)]\s+\S").expect("valid regex"));
static RE_ALT_OPT: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"^\s*([A-E])\s*[.)]\s+").expect("valid regex"));
static RE_ANSWER_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\s*(?:JAWAB|KUNCI|ANSWER)\s*[:=]\s*(.*)$").expect("valid regex"));
static RE_TYPE_LINE: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"(?i)^\s*TIPE\s*[:=]\s*(\d+)\s*$").expect("valid regex"));

const MAX_DOCX_XML_BYTES: u64 = 16 * 1024 * 1024;
const MAX_DOCX_IMAGE_BYTES: u64 = 10 * 1024 * 1024;
const MAX_DOCX_IMAGES: usize = 150;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImportedOptionDraft {
    pub option_html: String,
    pub is_correct: bool,
    pub meta_json: Option<Value>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ImportedQuestionDraft {
    pub question_type: i8,
    pub layout: i8,
    pub is_rtl: bool,
    pub case_sensitive: bool,
    pub prompt_html: String,
    pub reference_html: Option<String>,
    pub options: Vec<ImportedOptionDraft>,
    pub warnings: Vec<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct ImportPreviewResult {
    pub items: Vec<ImportedQuestionDraft>,
    pub extracted_media_count: usize,
    pub errors: Vec<String>,
}

pub fn contains_arabic(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(
            c as u32,
            0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF
        )
    })
}

/// Mem-parse teks soal (paste langsung atau hasil rekonstruksi paragraf Word).
/// Mendukung penanda legacy (`S:1)`, `A:)`, `JAWAB:`) maupun penanda nomor biasa (`1.`, `A.`, `KUNCI:`).
pub fn parse_paste_text(raw: &str) -> ImportPreviewResult {
    let lines: Vec<String> = raw
        .replace("\r\n", "\n")
        .replace('\r', "\n")
        .split('\n')
        .map(str::trim_end)
        .map(str::to_owned)
        .collect();

    parse_question_lines(&lines)
}

/// Mem-parse file Excel (`col[0]=prompt, col[1]=type, col[2]=answer, col[3..7]=options A..E`).
pub fn parse_excel_questions(bytes: &[u8]) -> laravel::Result<ImportPreviewResult> {
    let rows = read_sheet_rows(bytes)?;
    let mut items = Vec::new();
    let mut errors = Vec::new();

    for (idx, row) in rows.into_iter().enumerate() {
        let row_num = idx + 2;
        let raw_prompt = row.first().map(String::as_str).unwrap_or("").trim();
        if raw_prompt.is_empty() {
            continue;
        }

        let qtype = row
            .get(1)
            .and_then(|s| s.trim().parse::<i8>().ok())
            .filter(|t| question_type::is_valid(*t))
            .unwrap_or(question_type::PG);
        let raw_answer = row.get(2).map(String::as_str).unwrap_or("").trim();
        let raw_options: Vec<&str> = row
            .iter()
            .skip(3)
            .map(String::as_str)
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect();

        let prompt_html = sanitize_question_html(&format_plain_or_html(raw_prompt));
        if prompt_html.trim().is_empty() {
            errors.push(format!("Baris {row_num}: pertanyaan kosong setelah sanitasi."));
            continue;
        }

        let mut warnings = Vec::new();
        let mut is_rtl = contains_arabic(raw_prompt);
        let mut reference_html = None;
        let mut options = Vec::new();

        match qtype {
            question_type::ESSAY => {
                if !raw_answer.is_empty() {
                    reference_html = Some(sanitize_question_html(&format_plain_or_html(raw_answer)));
                }
            }
            question_type::SHORT_ANSWER => {
                let mut accepted: Vec<String> = raw_answer
                    .split(['|', ';'])
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_owned)
                    .collect();
                for opt in raw_options {
                    accepted.push(opt.to_owned());
                }
                if accepted.is_empty() {
                    warnings.push("Belum ada kata kunci jawaban singkat.".to_owned());
                }
                for ans in accepted {
                    is_rtl = is_rtl || contains_arabic(&ans);
                    options.push(ImportedOptionDraft {
                        option_html: sanitize_question_html(&ans),
                        is_correct: true,
                        meta_json: None,
                    });
                }
            }
            question_type::MATCHING => {
                for opt in raw_options {
                    let (left, right) = split_matching_pair(opt);
                    is_rtl = is_rtl || contains_arabic(left) || contains_arabic(right);
                    if right.is_empty() {
                        warnings.push(format!("Pasangan menjodohkan `{left}` belum dipisahkan dengan `||`."));
                    }
                    options.push(ImportedOptionDraft {
                        option_html: sanitize_question_html(&format_plain_or_html(left)),
                        is_correct: true,
                        meta_json: Some(serde_json::json!({ "pair": sanitize_question_html(right) })),
                    });
                }
                if options.len() < 2 {
                    warnings.push("Soal menjodohkan sebaiknya memiliki minimal 2 pasangan.".to_owned());
                }
            }
            question_type::ORDERING => {
                for (order_idx, opt) in raw_options.iter().enumerate() {
                    is_rtl = is_rtl || contains_arabic(opt);
                    options.push(ImportedOptionDraft {
                        option_html: sanitize_question_html(&format_plain_or_html(opt)),
                        is_correct: true,
                        meta_json: Some(serde_json::json!({ "correct_order": order_idx + 1 })),
                    });
                }
                if options.len() < 2 {
                    warnings.push("Soal mengurutkan membutuhkan minimal 2 item urutan.".to_owned());
                }
            }
            question_type::TRUE_FALSE => {
                let norm = raw_answer.to_ascii_uppercase();
                let is_true = norm == "B" || norm == "BENAR" || norm == "TRUE" || norm == "1";
                let is_false = norm == "S" || norm == "SALAH" || norm == "FALSE" || norm == "0";
                if !is_true && !is_false {
                    warnings.push("Kunci Benar/Salah tidak terbaca (`B`/`S`); default dipilih Benar.".to_owned());
                }
                options.push(ImportedOptionDraft {
                    option_html: "Benar".to_owned(),
                    is_correct: is_true || !is_false,
                    meta_json: None,
                });
                options.push(ImportedOptionDraft {
                    option_html: "Salah".to_owned(),
                    is_correct: is_false,
                    meta_json: None,
                });
            }
            question_type::AGREE_DISAGREE => {
                let norm = raw_answer.to_ascii_uppercase();
                let agree = norm == "S" || norm == "SETUJU" || norm == "1";
                let disagree = norm == "T" || norm == "TIDAK" || norm == "TIDAK SETUJU" || norm == "0";
                if !agree && !disagree {
                    warnings.push("Kunci Setuju/Tidak tidak terbaca (`Setuju`/`Tidak`); default Setuju.".to_owned());
                }
                options.push(ImportedOptionDraft {
                    option_html: "Setuju".to_owned(),
                    is_correct: agree || !disagree,
                    meta_json: Some(serde_json::json!({ "require_argument": true })),
                });
                options.push(ImportedOptionDraft {
                    option_html: "Tidak Setuju".to_owned(),
                    is_correct: disagree,
                    meta_json: Some(serde_json::json!({ "require_argument": true })),
                });
            }
            _ => {
                let correct_indices = parse_answer_letters(raw_answer);
                for (opt_idx, opt) in raw_options.iter().enumerate() {
                    is_rtl = is_rtl || contains_arabic(opt);
                    options.push(ImportedOptionDraft {
                        option_html: sanitize_question_html(&format_plain_or_html(opt)),
                        is_correct: correct_indices.contains(&opt_idx),
                        meta_json: None,
                    });
                }
                if options.len() < 2 {
                    warnings.push("Minimal 2 opsi jawaban dibutuhkan.".to_owned());
                }
                let correct_count = options.iter().filter(|o| o.is_correct).count();
                if correct_count == 0 {
                    warnings.push("Belum ada kunci jawaban yang cocok.".to_owned());
                }
            }
        }

        items.push(ImportedQuestionDraft {
            question_type: qtype,
            layout: question_layout::STANDARD,
            is_rtl,
            case_sensitive: false,
            prompt_html,
            reference_html,
            options,
            warnings,
        });
    }

    Ok(ImportPreviewResult {
        items,
        extracted_media_count: 0,
        errors,
    })
}

/// Mem-parse dokumen Word `.docx`, mengekstrak gambar tertanam menjadi WebP ke disk `media`
/// milik bank soal, lalu mengembalikan draf pratinjau tanpa menulis ke tabel `questions`.
pub async fn parse_docx_questions(
    bytes: &[u8],
    directory: &MediaDirectory,
) -> laravel::Result<ImportPreviewResult> {
    let cursor = Cursor::new(bytes);
    let mut archive = ZipArchive::new(cursor)
        .map_err(|err| laravel::Error::msg(format!("File Word (.docx) tidak valid: {err}")))?;

    let rels_xml = read_zip_string_optional(
        &mut archive,
        "word/_rels/document.xml.rels",
        MAX_DOCX_XML_BYTES,
    )?;
    let document_xml =
        read_zip_string_optional(&mut archive, "word/document.xml", MAX_DOCX_XML_BYTES)?
            .ok_or_else(|| {
                laravel::Error::msg("Isi utama `word/document.xml` tidak ditemukan di dalam .docx.")
            })?;

    let rel_targets = parse_rels_xml(rels_xml.as_deref().unwrap_or(""));
    let mut extracted_media_urls: HashMap<String, String> = HashMap::new();
    let mut warnings_global: Vec<String> = Vec::new();
    let mut extracted_media_count = 0usize;

    let disk = storage::disk("media")?;

    for (rel_id, target) in rel_targets {
        if extracted_media_count >= MAX_DOCX_IMAGES {
            warnings_global.push(
                "Jumlah gambar di dalam .docx melebihi batas maksimum (150); gambar sisanya dilewati."
                    .to_owned(),
            );
            break;
        }

        let zip_path = if target.starts_with("word/") {
            target.clone()
        } else {
            format!("word/{}", target.trim_start_matches('/'))
        };

        let Some(raw_bytes) =
            read_zip_bytes_optional(&mut archive, &zip_path, MAX_DOCX_IMAGE_BYTES)?
        else {
            continue;
        };

        match encode_image_to_webp(&raw_bytes) {
            Ok(webp_bytes) => {
                let filename = format!("{}.webp", str::uuid7());
                let relative_path = format!("{}/{}", directory.slug, filename);
                let size_bytes = webp_bytes.len() as i64;
                disk.put(&relative_path, webp_bytes).await?;

                create!(MediaFile {
                    directory_id: directory.id,
                    filename: &filename,
                    relative_path: &relative_path,
                    mime_type: "image/webp",
                    extension: "webp",
                    size_bytes,
                })
                .await?;

                extracted_media_urls.insert(rel_id, format!("/media/{relative_path}"));
                extracted_media_count += 1;
            }
            Err(_) => {
                warnings_global.push(format!(
                    "Gambar `{zip_path}` menggunakan format vektor/WMF yang tidak didukung browser."
                ));
            }
        }
    }

    let paragraphs = extract_docx_paragraphs(&document_xml, &extracted_media_urls);
    let mut result = parse_question_lines(&paragraphs);
    result.extracted_media_count = extracted_media_count;
    result.errors.extend(warnings_global);
    Ok(result)
}

fn parse_question_lines(lines: &[String]) -> ImportPreviewResult {
    let uses_legacy = lines.iter().any(|l| RE_LEGACY_START.is_match(l));

    let mut raw_blocks: Vec<Vec<String>> = Vec::new();
    let mut current_block: Vec<String> = Vec::new();

    for line in lines {
        let is_start = if uses_legacy {
            RE_LEGACY_START.is_match(line)
        } else {
            RE_ALT_START.is_match(line)
        };

        if is_start {
            if !current_block.is_empty() {
                raw_blocks.push(current_block);
                current_block = Vec::new();
            }
            current_block.push(line.clone());
        } else if !current_block.is_empty() || !line.trim().is_empty() {
            current_block.push(line.clone());
        }
    }
    if !current_block.is_empty() {
        raw_blocks.push(current_block);
    }

    let mut items = Vec::new();
    let mut errors = Vec::new();

    for (block_idx, block_lines) in raw_blocks.into_iter().enumerate() {
        let mut prompt_parts: Vec<String> = Vec::new();
        let mut option_slots: Vec<(usize, Vec<String>)> = Vec::new();
        let mut current_opt: Option<(usize, Vec<String>)> = None;
        let mut answer_raw = String::new();
        let mut explicit_type: Option<i8> = None;

        for (line_idx, raw_line) in block_lines.iter().enumerate() {
            let trimmed = raw_line.trim();
            if trimmed.is_empty() {
                continue;
            }

            if let Some(cap) = RE_TYPE_LINE.captures(trimmed) {
                if let Some(parsed) = cap.get(1).and_then(|m| m.as_str().parse::<i8>().ok())
                    && question_type::is_valid(parsed)
                {
                    explicit_type = Some(parsed);
                }
                continue;
            }

            if let Some(cap) = RE_ANSWER_LINE.captures(trimmed) {
                if let Some(opt) = current_opt.take() {
                    option_slots.push(opt);
                }
                answer_raw = cap.get(1).map_or("", |m| m.as_str()).trim().to_owned();
                continue;
            }

            let opt_match = if uses_legacy {
                RE_LEGACY_OPT.captures(trimmed)
            } else {
                RE_LEGACY_OPT.captures(trimmed).or_else(|| RE_ALT_OPT.captures(trimmed))
            };

            if let Some(cap) = opt_match
                && let Some(letter_match) = cap.get(1)
                && let Some(full_match) = cap.get(0)
            {
                if let Some(prev) = current_opt.take() {
                    option_slots.push(prev);
                }
                let letter = letter_match.as_str().to_ascii_uppercase();
                let idx = (letter.as_bytes()[0] - b'A') as usize;
                let rest = trimmed[full_match.end()..].trim().to_owned();
                current_opt = Some((idx, vec![rest]));
                continue;
            }

            let cleaned_line = if line_idx == 0 {
                if uses_legacy {
                    RE_LEGACY_START.replace(trimmed, "").trim().to_owned()
                } else {
                    strip_leading_number(trimmed)
                }
            } else {
                trimmed.to_owned()
            };

            if let Some((_, ref mut lines_acc)) = current_opt {
                lines_acc.push(cleaned_line);
            } else if !cleaned_line.is_empty() {
                prompt_parts.push(cleaned_line);
            }
        }

        if let Some(prev) = current_opt.take() {
            option_slots.push(prev);
        }

        let prompt_joined = prompt_parts.join("<br />");
        let prompt_html = sanitize_question_html(&format_plain_or_html(&prompt_joined));
        if prompt_html.trim().is_empty() {
            errors.push(format!("Blok soal ke-{} tidak memiliki teks pertanyaan.", block_idx + 1));
            continue;
        }

        let mut is_rtl = contains_arabic(&prompt_joined);
        let mut warnings = Vec::new();
        let mut reference_html = None;

        let inferred_type = explicit_type.unwrap_or_else(|| {
            if !option_slots.is_empty() {
                let letters = parse_answer_letters(&answer_raw);
                if letters.len() > 1 {
                    question_type::PG_COMPLEX
                } else {
                    question_type::PG
                }
            } else {
                let upper = answer_raw.to_ascii_uppercase();
                if matches!(upper.as_str(), "BENAR" | "SALAH") {
                    question_type::TRUE_FALSE
                } else if matches!(upper.as_str(), "SETUJU" | "TIDAK SETUJU") {
                    question_type::AGREE_DISAGREE
                } else {
                    question_type::ESSAY
                }
            }
        });

        let mut options = Vec::new();
        match inferred_type {
            question_type::ESSAY => {
                if !answer_raw.is_empty() {
                    reference_html = Some(sanitize_question_html(&format_plain_or_html(&answer_raw)));
                }
            }
            question_type::TRUE_FALSE => {
                let upper = answer_raw.to_ascii_uppercase();
                let is_false = matches!(upper.as_str(), "S" | "SALAH" | "FALSE" | "0");
                options.push(ImportedOptionDraft {
                    option_html: "Benar".to_owned(),
                    is_correct: !is_false,
                    meta_json: None,
                });
                options.push(ImportedOptionDraft {
                    option_html: "Salah".to_owned(),
                    is_correct: is_false,
                    meta_json: None,
                });
            }
            question_type::AGREE_DISAGREE => {
                let upper = answer_raw.to_ascii_uppercase();
                let is_disagree = matches!(upper.as_str(), "T" | "TIDAK" | "TIDAK SETUJU" | "0");
                options.push(ImportedOptionDraft {
                    option_html: "Setuju".to_owned(),
                    is_correct: !is_disagree,
                    meta_json: Some(serde_json::json!({ "require_argument": true })),
                });
                options.push(ImportedOptionDraft {
                    option_html: "Tidak Setuju".to_owned(),
                    is_correct: is_disagree,
                    meta_json: Some(serde_json::json!({ "require_argument": true })),
                });
            }
            question_type::SHORT_ANSWER => {
                for ans in answer_raw.split(['|', ';']).map(str::trim).filter(|s| !s.is_empty()) {
                    is_rtl = is_rtl || contains_arabic(ans);
                    options.push(ImportedOptionDraft {
                        option_html: sanitize_question_html(ans),
                        is_correct: true,
                        meta_json: None,
                    });
                }
                if options.is_empty() {
                    warnings.push("Belum ada kunci jawaban untuk isian singkat.".to_owned());
                }
            }
            _ => {
                let correct_indices = parse_answer_letters(&answer_raw);
                for (slot_idx, opt_lines) in option_slots {
                    let joined = opt_lines.join("<br />");
                    is_rtl = is_rtl || contains_arabic(&joined);
                    options.push(ImportedOptionDraft {
                        option_html: sanitize_question_html(&format_plain_or_html(&joined)),
                        is_correct: correct_indices.contains(&slot_idx),
                        meta_json: None,
                    });
                }
                if options.len() < 2 {
                    warnings.push("Minimal 2 opsi jawaban dibutuhkan.".to_owned());
                } else if !options.iter().any(|o| o.is_correct) {
                    warnings.push("Kunci jawaban (JAWAB:) belum ditemukan atau tidak cocok.".to_owned());
                }
            }
        }

        items.push(ImportedQuestionDraft {
            question_type: inferred_type,
            layout: question_layout::STANDARD,
            is_rtl,
            case_sensitive: false,
            prompt_html,
            reference_html,
            options,
            warnings,
        });
    }

    ImportPreviewResult {
        items,
        extracted_media_count: 0,
        errors,
    }
}

fn strip_leading_number(text: &str) -> String {
    if let Some(pos) = text.find(['.', ')'])
        && text[..pos].trim().chars().all(|c| c.is_ascii_digit())
    {
        return text[pos + 1..].trim().to_owned();
    }
    text.to_owned()
}

fn format_plain_or_html(text: &str) -> String {
    let trimmed = text.trim();
    if trimmed.contains("<p") || trimmed.contains("<img") || trimmed.contains("<br") {
        trimmed.to_owned()
    } else {
        format!("<p>{trimmed}</p>")
    }
}

fn split_matching_pair(raw: &str) -> (&str, &str) {
    for sep in ["||", "->", "::", "=="] {
        if let Some((left, right)) = raw.split_once(sep) {
            return (left.trim(), right.trim());
        }
    }
    (raw.trim(), "")
}

fn parse_answer_letters(raw: &str) -> Vec<usize> {
    raw.split(|c: char| !c.is_ascii_alphabetic())
        .filter_map(|tok| {
            let trimmed = tok.trim().to_ascii_uppercase();
            if trimmed.len() == 1 {
                let b = trimmed.as_bytes()[0];
                if (b'A'..=b'E').contains(&b) {
                    return Some((b - b'A') as usize);
                }
            }
            None
        })
        .collect()
}

fn read_zip_string_optional<R: Read + std::io::Seek>(
    archive: &mut ZipArchive<R>,
    name: &str,
    max_bytes: u64,
) -> laravel::Result<Option<String>> {
    let Some(bytes) = read_zip_bytes_optional(archive, name, max_bytes)? else {
        return Ok(None);
    };
    let text = String::from_utf8(bytes)
        .map_err(|err| laravel::Error::msg(format!("Encoding XML pada `{name}` tidak valid: {err}")))?;
    Ok(Some(text))
}

fn read_zip_bytes_optional<R: Read + std::io::Seek>(
    archive: &mut ZipArchive<R>,
    name: &str,
    max_bytes: u64,
) -> laravel::Result<Option<Vec<u8>>> {
    let Ok(entry) = archive.by_name(name) else {
        return Ok(None);
    };
    let mut buf = Vec::new();
    entry
        .take(max_bytes.saturating_add(1))
        .read_to_end(&mut buf)
        .map_err(|err| laravel::Error::msg(format!("Gagal membaca `{name}` dari .docx: {err}")))?;
    if buf.len() as u64 > max_bytes {
        return Err(laravel::Error::msg(format!(
            "Ukuran entri `{name}` pada .docx melebihi batas aman dekompresi."
        )));
    }
    Ok(Some(buf))
}

fn parse_rels_xml(xml: &str) -> HashMap<String, String> {
    let mut map = HashMap::new();
    if xml.trim().is_empty() {
        return map;
    }

    let mut reader = Reader::from_str(xml);
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e) | Event::Empty(ref e)) => {
                if e.local_name().as_ref() == b"Relationship" {
                    let mut id = None;
                    let mut target = None;
                    for attr in e.attributes().flatten() {
                        let key = attr.key.local_name();
                        let val = attr
                            .unescape_value()
                            .map(|v| v.into_owned())
                            .unwrap_or_else(|_| String::from_utf8_lossy(&attr.value).into_owned());
                        match key.as_ref() {
                            b"Id" => id = Some(val),
                            b"Target" => target = Some(val),
                            _ => {}
                        }
                    }
                    if let (Some(id), Some(target)) = (id, target)
                        && target.contains("media/")
                    {
                        map.insert(id, target);
                    }
                }
            }
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }

    map
}

fn extract_docx_paragraphs(xml: &str, media_urls: &HashMap<String, String>) -> Vec<String> {
    let mut paragraphs = Vec::new();
    let mut current = String::new();
    let mut in_paragraph = false;
    let mut in_text = false;
    let mut reader = Reader::from_str(xml);
    let mut buf = Vec::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(ref e)) => match e.local_name().as_ref() {
                b"p" => {
                    in_paragraph = true;
                    current.clear();
                }
                b"t" if in_paragraph => in_text = true,
                b"blip" | b"imagedata" if in_paragraph => {
                    append_blip_image(&mut current, e, media_urls);
                }
                _ => {}
            },
            Ok(Event::Empty(ref e)) => match e.local_name().as_ref() {
                b"br" | b"cr" if in_paragraph => current.push_str("<br />"),
                b"tab" if in_paragraph => current.push(' '),
                b"blip" | b"imagedata" if in_paragraph => {
                    append_blip_image(&mut current, e, media_urls);
                }
                b"p" => paragraphs.push(String::new()),
                _ => {}
            },
            Ok(Event::Text(ref e)) if in_paragraph && in_text => {
                if let Ok(text) = e.unescape() {
                    current.push_str(&escape_basic_html(&text));
                }
            }
            Ok(Event::End(ref e)) => match e.local_name().as_ref() {
                b"t" => in_text = false,
                b"p" => {
                    in_paragraph = false;
                    in_text = false;
                    if !current.trim().is_empty() {
                        paragraphs.push(current.trim().to_owned());
                    }
                    current.clear();
                }
                _ => {}
            },
            Ok(Event::Eof) | Err(_) => break,
            _ => {}
        }
        buf.clear();
    }

    paragraphs
}

fn append_blip_image(
    out: &mut String,
    element: &quick_xml::events::BytesStart<'_>,
    media_urls: &HashMap<String, String>,
) {
    for attr in element.attributes().flatten() {
        let local = attr.key.local_name();
        if matches!(local.as_ref(), b"embed" | b"id") {
            let rel_id = attr
                .unescape_value()
                .map(|v| v.into_owned())
                .unwrap_or_else(|_| String::from_utf8_lossy(&attr.value).into_owned());
            if let Some(url) = media_urls.get(&rel_id) {
                out.push_str(&format!(r#" <img src="{url}" alt="Gambar soal" /> "#));
            }
        }
    }
}

fn escape_basic_html(raw: &str) -> String {
    raw.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
