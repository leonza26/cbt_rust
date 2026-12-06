use std::collections::HashMap;

use laravel::db;
use laravel::http::UploadedFile;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::validation::invalid;
use serde::Serialize;
use serde_json::Value;

use crate::http::handlers::media::MediaFileDto;
use crate::models::{
    AuditLog, BankWeights, MediaDirectory, MediaFile, Question, QuestionBank, QuestionBankPolicy,
    QuestionOption, User, question_layout, question_type,
};
use crate::services::html_sanitizer::sanitize_question_html;
use crate::services::question_import::{
    ImportPreviewResult, ImportedOptionDraft, ImportedQuestionDraft, parse_docx_questions,
    parse_excel_questions, parse_paste_text,
};

#[laravel::input]
pub struct SaveQuestionOptionInput {
    #[validate(max_length(65535))]
    pub option_html: String,
    #[serde(default)]
    pub is_correct: bool,
    #[validate(max_length(65535))]
    pub pair_text: Option<String>,
    pub correct_order: Option<i32>,
    #[serde(default)]
    pub require_argument: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveQuestionInput {
    #[validate(required, min_value(1), max_value(9))]
    pub question_type: i8,
    #[validate(required, min_value(1), max_value(4))]
    pub layout: i8,
    #[serde(default)]
    pub case_sensitive: bool,
    #[serde(default)]
    pub is_rtl: bool,
    #[validate(required)]
    pub prompt_html: String,
    pub reference_html: Option<String>,
    #[validate(max_length(500))]
    pub audio_path: Option<String>,
    #[serde(default)]
    #[validate(min_value(0), max_value(10))]
    pub max_audio_plays: i8,
    #[validate(max_length(16))]
    pub direction: Option<String>,
    #[serde(default)]
    pub options: Vec<SaveQuestionOptionInput>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ImportPreviewInput {
    #[validate(required, one_of("docx", "excel", "paste"))]
    pub mode: String,
    #[validate(file, max_kilobytes(20480))]
    pub file: Option<UploadedFile>,
    pub raw_text: Option<String>,
}

#[laravel::input]
pub struct ImportCommitOptionInput {
    pub option_html: String,
    #[serde(default)]
    pub is_correct: bool,
    pub meta_json: Option<Value>,
}

#[laravel::input]
pub struct ImportCommitItemInput {
    #[validate(required, min_value(1), max_value(9))]
    pub question_type: i8,
    #[validate(required, min_value(1), max_value(4))]
    pub layout: i8,
    #[serde(default)]
    pub is_rtl: bool,
    #[serde(default)]
    pub case_sensitive: bool,
    #[validate(required)]
    pub prompt_html: String,
    pub reference_html: Option<String>,
    #[serde(default)]
    pub options: Vec<ImportCommitOptionInput>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ImportCommitInput {
    #[validate(required, min_items(1), max_items(200))]
    pub items: Vec<ImportCommitItemInput>,
}

#[derive(Serialize)]
struct OptionDto {
    id: Uuid,
    sort_order: i32,
    option_html: String,
    is_correct: bool,
    meta_json: Option<Value>,
}

#[derive(Serialize)]
struct QuestionDto {
    id: Uuid,
    question_type: i8,
    layout: i8,
    case_sensitive: bool,
    is_rtl: bool,
    prompt_html: String,
    reference_html: Option<String>,
    audio_path: Option<String>,
    max_audio_plays: i8,
    direction: String,
    options: Vec<OptionDto>,
}

pub async fn editor(
    Authenticated(user): Authenticated<User>,
    bank: QuestionBank,
) -> laravel::Result<Page> {
    user.authorize(QuestionBankPolicy::manage, &bank).await?;

    let full_bank = QuestionBank::query()
        .filter(QuestionBank::id.eq(bank.id))
        .with((QuestionBank::subject, QuestionBank::directory))
        .first()
        .await?
        .ok_or_else(|| laravel::Error::msg("Bank soal tidak ditemukan."))?;

    let questions_raw = Question::query()
        .filter(Question::question_bank_id.eq(bank.id))
        .filter(Question::deleted_at.is_null())
        .with(Question::options.query(|opts| {
            opts.filter(QuestionOption::deleted_at.is_null())
                .order_by(QuestionOption::sort_order.asc())
        }))
        .order_by(Question::created_at.asc())
        .get()
        .await?;

    let mut type_counts: HashMap<i8, usize> = HashMap::new();
    let questions: Vec<QuestionDto> = questions_raw
        .into_iter()
        .map(|q| {
            *type_counts.entry(q.question_type).or_insert(0) += 1;
            QuestionDto {
                id: q.id,
                question_type: q.question_type,
                layout: q.layout,
                case_sensitive: q.case_sensitive,
                is_rtl: q.is_rtl,
                prompt_html: q.prompt_html,
                reference_html: q.reference_html,
                audio_path: q.audio_path,
                max_audio_plays: q.max_audio_plays,
                direction: q.direction.unwrap_or_else(|| if q.is_rtl { "rtl".to_owned() } else { "ltr".to_owned() }),
                options: q
                    .options
                    .iter()
                    .map(|o| OptionDto {
                        id: o.id,
                        sort_order: o.sort_order,
                        option_html: o.option_html.clone(),
                        is_correct: o.is_correct,
                        meta_json: o.meta_json.clone(),
                    })
                    .collect(),
            }
        })
        .collect();

    let media_files: Vec<MediaFileDto> = MediaFile::query()
        .filter(MediaFile::directory_id.eq(full_bank.directory_id))
        .filter(MediaFile::deleted_at.is_null())
        .order_by(MediaFile::created_at.desc())
        .get()
        .await?
        .into_iter()
        .map(MediaFileDto::from)
        .collect();

    let weights = BankWeights::from_value(&full_bank.weights_json);
    let bank_dto = serde_json::json!({
        "id": full_bank.id,
        "code": full_bank.code,
        "subject_code": full_bank.subject.code,
        "subject_name": full_bank.subject.name,
        "directory_id": full_bank.directory_id,
        "directory_name": full_bank.directory.name,
        "is_locked": full_bank.is_locked,
        "option_count_pg": full_bank.option_count_pg,
        "option_count_listening": full_bank.option_count_listening,
        "quota_pg": full_bank.quota_pg,
        "quota_listening": full_bank.quota_listening,
        "quota_essay": full_bank.quota_essay,
        "quota_pg_complex": full_bank.quota_pg_complex,
        "quota_short_answer": full_bank.quota_short_answer,
        "quota_matching": full_bank.quota_matching,
        "quota_ordering": full_bank.quota_ordering,
        "quota_true_false": full_bank.quota_true_false,
        "quota_agree_disagree": full_bank.quota_agree_disagree,
        "weights": weights,
        "type_counts": type_counts,
    });

    Ok(inertia::render(
        "BankSoal/Editor",
        props! {
            bank => bank_dto,
            questions => questions,
            mediaFiles => media_files,
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    bank: QuestionBank,
    Valid(form): Valid<SaveQuestionInput>,
) -> laravel::Result<Redirect> {
    user.authorize(QuestionBankPolicy::edit_questions, &bank).await?;

    let normalized = normalize_and_validate_question(&form)?;

    let created_id = db::transaction(async |_| {
        let q = create!(Question {
            question_bank_id: bank.id,
            question_type: normalized.question_type,
            layout: normalized.layout,
            case_sensitive: normalized.case_sensitive,
            is_rtl: normalized.is_rtl,
            prompt_html: &normalized.prompt_html,
            reference_html: normalized.reference_html.clone(),
            audio_path: normalized.audio_path.clone(),
            max_audio_plays: normalized.max_audio_plays,
            direction: Some(if normalized.is_rtl { "rtl".to_owned() } else { "ltr".to_owned() }),
        })
        .await?;

        for (idx, opt) in normalized.options.iter().enumerate() {
            create!(QuestionOption {
                question_id: q.id,
                sort_order: idx as i32,
                option_html: &opt.option_html,
                is_correct: opt.is_correct,
                meta_json: opt.meta_json.clone(),
            })
            .await?;
        }

        Ok::<_, laravel::Error>(q.id)
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "question.create",
        "questions",
        Some(created_id.to_string()),
        Some(serde_json::json!({ "bank_id": bank.id, "type": normalized.question_type })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Soal berhasil ditambahkan ke bank soal."))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    bank: QuestionBank,
    mut question: Question,
    Valid(form): Valid<SaveQuestionInput>,
) -> laravel::Result<Redirect> {
    user.authorize(QuestionBankPolicy::edit_questions, &bank).await?;
    if question.question_bank_id != bank.id || question.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let normalized = normalize_and_validate_question(&form)?;
    let now = laravel::now();
    let qid = question.id;

    db::transaction(async |_| {
        update!(question {
            question_type: normalized.question_type,
            layout: normalized.layout,
            case_sensitive: normalized.case_sensitive,
            is_rtl: normalized.is_rtl,
            prompt_html: &normalized.prompt_html,
            reference_html: normalized.reference_html.clone(),
            audio_path: normalized.audio_path.clone(),
            max_audio_plays: normalized.max_audio_plays,
            direction: Some(if normalized.is_rtl { "rtl".to_owned() } else { "ltr".to_owned() }),
        })
        .await?;

        update!(QuestionOption::query()
            .filter(QuestionOption::question_id.eq(qid))
            .filter(QuestionOption::deleted_at.is_null())
        {
            deleted_at: Some(now),
            deleted_by: Some(user.id),
        })
        .await?;

        for (idx, opt) in normalized.options.iter().enumerate() {
            create!(QuestionOption {
                question_id: qid,
                sort_order: idx as i32,
                option_html: &opt.option_html,
                is_correct: opt.is_correct,
                meta_json: opt.meta_json.clone(),
            })
            .await?;
        }

        Ok::<_, laravel::Error>(())
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "question.update",
        "questions",
        Some(qid.to_string()),
        Some(serde_json::json!({ "bank_id": bank.id, "type": normalized.question_type })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Soal berhasil diperbarui."))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    bank: QuestionBank,
    mut question: Question,
) -> laravel::Result<Redirect> {
    user.authorize(QuestionBankPolicy::edit_questions, &bank).await?;
    if question.question_bank_id != bank.id || question.deleted_at.is_some() {
        laravel::abort!(404);
    }

    let now = laravel::now();
    let qid = question.id;

    db::transaction(async |_| {
        update!(QuestionOption::query().filter(QuestionOption::question_id.eq(qid)) {
            deleted_at: Some(now.clone()),
            deleted_by: Some(user.id),
        })
        .await?;

        update!(question {
            deleted_at: Some(now),
            deleted_by: Some(user.id),
        })
        .await?;

        Ok::<_, laravel::Error>(())
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "question.delete",
        "questions",
        Some(qid.to_string()),
        Some(serde_json::json!({ "bank_id": bank.id })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", "Soal berhasil dihapus."))
}

pub async fn import_preview(
    Authenticated(user): Authenticated<User>,
    bank: QuestionBank,
    Valid(form): Valid<ImportPreviewInput>,
) -> laravel::Result<Json<ImportPreviewResult>> {
    user.authorize(QuestionBankPolicy::edit_questions, &bank).await?;

    let preview = match form.mode.as_str() {
        "docx" => {
            let Some(file) = form.file.as_ref() else {
                invalid!(file => "File Word (.docx) wajib diunggah.");
            };
            let ext = file
                .client_extension()
                .or_else(|| file.extension())
                .unwrap_or("")
                .to_ascii_lowercase();
            if ext != "docx" {
                invalid!(file => "Hanya mendukung format Microsoft Word `.docx` (bukan `.doc` lama).");
            }
            let directory = MediaDirectory::find_or_fail(bank.directory_id).await?;
            let bytes = file.bytes().await?;
            parse_docx_questions(&bytes, &directory).await?
        }
        "excel" => {
            let Some(file) = form.file.as_ref() else {
                invalid!(file => "File Excel (.xlsx / .xls) wajib diunggah.");
            };
            let bytes = file.bytes().await?;
            parse_excel_questions(&bytes)?
        }
        _ => {
            let raw = form.raw_text.as_deref().map(str::trim).unwrap_or("");
            if raw.is_empty() {
                invalid!(raw_text => "Tempelkan naskah soal terlebih dahulu untuk pratinjau.");
            }
            parse_paste_text(raw)
        }
    };

    Ok(Json(preview))
}

pub async fn import_commit(
    Authenticated(user): Authenticated<User>,
    bank: QuestionBank,
    Valid(form): Valid<ImportCommitInput>,
) -> laravel::Result<Redirect> {
    user.authorize(QuestionBankPolicy::edit_questions, &bank).await?;

    let mut drafts: Vec<ImportedQuestionDraft> = Vec::new();
    for item in form.items {
        let prompt_html = sanitize_question_html(&item.prompt_html);
        if prompt_html.trim().is_empty() {
            continue;
        }
        let reference_html = item
            .reference_html
            .as_deref()
            .map(sanitize_question_html)
            .filter(|s| !s.trim().is_empty());

        let options = item
            .options
            .into_iter()
            .filter_map(|opt| {
                let html = sanitize_question_html(&opt.option_html);
                if html.trim().is_empty() {
                    return None;
                }
                let meta_json = opt.meta_json.map(sanitize_meta_json);
                Some(ImportedOptionDraft {
                    option_html: html,
                    is_correct: opt.is_correct,
                    meta_json,
                })
            })
            .collect();

        drafts.push(ImportedQuestionDraft {
            question_type: item.question_type,
            layout: if question_layout::is_valid(item.layout) {
                item.layout
            } else {
                question_layout::STANDARD
            },
            is_rtl: item.is_rtl,
            case_sensitive: item.case_sensitive,
            prompt_html,
            reference_html,
            options,
            warnings: Vec::new(),
        });
    }

    if drafts.is_empty() {
        invalid!(items => "Tidak ada butir soal valid yang siap disimpan.");
    }

    let inserted_count = drafts.len();
    db::transaction(async |_| {
        for draft in &drafts {
            let q = create!(Question {
                question_bank_id: bank.id,
                question_type: draft.question_type,
                layout: draft.layout,
                case_sensitive: draft.case_sensitive,
                is_rtl: draft.is_rtl,
                prompt_html: &draft.prompt_html,
                reference_html: draft.reference_html.clone(),
                direction: Some(if draft.is_rtl { "rtl".to_owned() } else { "ltr".to_owned() }),
            })
            .await?;

            for (idx, opt) in draft.options.iter().enumerate() {
                create!(QuestionOption {
                    question_id: q.id,
                    sort_order: idx as i32,
                    option_html: &opt.option_html,
                    is_correct: opt.is_correct,
                    meta_json: opt.meta_json.clone(),
                })
                .await?;
            }
        }
        Ok::<_, laravel::Error>(())
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "question.import",
        "questions",
        Some(bank.id.to_string()),
        Some(serde_json::json!({ "inserted": inserted_count })),
        None,
    )
    .await?;

    Ok(Redirect::back().with(
        "status",
        format!("{inserted_count} soal hasil impor berhasil disimpan ke bank soal."),
    ))
}

struct NormalizedQuestion {
    question_type: i8,
    layout: i8,
    case_sensitive: bool,
    is_rtl: bool,
    prompt_html: String,
    reference_html: Option<String>,
    audio_path: Option<String>,
    max_audio_plays: i8,
    options: Vec<ImportedOptionDraft>,
}

fn normalize_and_validate_question(form: &SaveQuestionInput) -> laravel::Result<NormalizedQuestion> {
    if !question_type::is_valid(form.question_type) {
        invalid!(question_type => "Tipe soal tidak valid.");
    }
    if !question_layout::is_valid(form.layout) {
        invalid!(layout => "Layout soal tidak valid.");
    }

    let prompt_html = sanitize_question_html(&form.prompt_html);
    if prompt_html.trim().is_empty() {
        invalid!(prompt_html => "Teks pertanyaan tidak boleh kosong.");
    }

    let reference_html = form
        .reference_html
        .as_deref()
        .map(sanitize_question_html)
        .filter(|s| !s.trim().is_empty());

    let audio_path = form
        .audio_path
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(|path| {
            if !path.starts_with("/media/") || path.contains("..") {
                return Err(());
            }
            Ok(path.to_owned())
        })
        .transpose()
        .map_err(|()| {
            laravel::Error::msg("Path audio harus berasal dari direktori media internal (/media/...).")
        })?;

    if form.question_type == question_type::LISTENING && audio_path.is_none() {
        invalid!(audio_path => "Soal Listening wajib memiliki file audio MP3/WAV/OGG.");
    }

    let mut options: Vec<ImportedOptionDraft> = Vec::new();
    for (idx, opt) in form.options.iter().enumerate() {
        let html = sanitize_question_html(&opt.option_html);
        if html.trim().is_empty() {
            continue;
        }
        let meta_json = match form.question_type {
            question_type::MATCHING => {
                let pair = opt
                    .pair_text
                    .as_deref()
                    .map(sanitize_question_html)
                    .unwrap_or_default();
                if pair.trim().is_empty() {
                    invalid!(options => format!("Pasangan kanan baris ke-{} wajib diisi.", idx + 1));
                }
                Some(serde_json::json!({ "pair": pair }))
            }
            question_type::ORDERING => {
                let order = opt.correct_order.unwrap_or((idx + 1) as i32);
                Some(serde_json::json!({ "correct_order": order }))
            }
            question_type::AGREE_DISAGREE => Some(serde_json::json!({ "require_argument": true })),
            _ => None,
        };

        options.push(ImportedOptionDraft {
            option_html: html,
            is_correct: match form.question_type {
                question_type::SHORT_ANSWER | question_type::MATCHING | question_type::ORDERING => true,
                _ => opt.is_correct,
            },
            meta_json,
        });
    }

    match form.question_type {
        question_type::PG | question_type::LISTENING => {
            if options.len() < 2 {
                invalid!(options => "Soal pilihan ganda membutuhkan minimal 2 opsi jawaban.");
            }
            let correct_count = options.iter().filter(|o| o.is_correct).count();
            if correct_count != 1 {
                invalid!(options => "Pilih tepat 1 kunci jawaban benar.");
            }
        }
        question_type::PG_COMPLEX => {
            if options.len() < 2 {
                invalid!(options => "PG Kompleks membutuhkan minimal 2 opsi jawaban.");
            }
            if !options.iter().any(|o| o.is_correct) {
                invalid!(options => "Pilih minimal 1 kunci jawaban benar untuk PG Kompleks.");
            }
        }
        question_type::MATCHING => {
            if options.len() < 2 {
                invalid!(options => "Menjodohkan membutuhkan minimal 2 pasang pernyataan.");
            }
        }
        question_type::ORDERING => {
            if options.len() < 2 {
                invalid!(options => "Mengurutkan membutuhkan minimal 2 item.");
            }
        }
        question_type::SHORT_ANSWER => {
            if options.is_empty() {
                invalid!(options => "Isian Singkat membutuhkan minimal 1 kata kunci jawaban yang diterima.");
            }
        }
        question_type::TRUE_FALSE => {
            if options.len() != 2 || options.iter().filter(|o| o.is_correct).count() != 1 {
                invalid!(options => "Benar/Salah harus berisi 2 opsi dengan tepat 1 kunci benar.");
            }
        }
        question_type::AGREE_DISAGREE => {
            if options.len() != 2 || options.iter().filter(|o| o.is_correct).count() != 1 {
                invalid!(options => "Setuju/Tidak harus berisi 2 opsi dengan tepat 1 kunci benar.");
            }
        }
        question_type::ESSAY => {}
        _ => invalid!(question_type => "Tipe soal tidak didukung."),
    }

    Ok(NormalizedQuestion {
        question_type: form.question_type,
        layout: form.layout,
        case_sensitive: form.case_sensitive,
        is_rtl: form.is_rtl,
        prompt_html,
        reference_html,
        audio_path,
        max_audio_plays: form.max_audio_plays,
        options,
    })
}

fn sanitize_meta_json(meta: Value) -> Value {
    let Some(obj) = meta.as_object() else {
        return meta;
    };
    let mut cleaned = serde_json::Map::new();
    if let Some(pair) = obj.get("pair").and_then(Value::as_str) {
        cleaned.insert("pair".to_owned(), Value::String(sanitize_question_html(pair)));
    }
    if let Some(order) = obj.get("correct_order").and_then(Value::as_i64) {
        cleaned.insert("correct_order".to_owned(), serde_json::json!(order));
    }
    if let Some(req_arg) = obj.get("require_argument").and_then(Value::as_bool) {
        cleaned.insert("require_argument".to_owned(), Value::Bool(req_arg));
    }
    Value::Object(cleaned)
}
