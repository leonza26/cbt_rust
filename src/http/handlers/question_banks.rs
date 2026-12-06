use laravel::db;
use laravel::inertia::{self, Page, props};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::str::{self, Uuid};
use laravel::validation::invalid;
use serde::Serialize;

use crate::models::{
    AuditLog, BankWeights, MediaDirectory, Question, QuestionBank, QuestionBankPolicy,
    QuestionOption, Subject, User, UserRole,
};
use crate::services::media::slugify_directory;

#[laravel::query]
pub struct QuestionBankFilters {
    pub search: Option<String>,
    pub subject_id: Option<Uuid>,
}

#[laravel::input]
pub struct BankWeightsInput {
    #[serde(default)]
    #[validate(min_value(0), max_value(100))]
    pub pilihan_ganda: i32,
    #[serde(default)]
    #[validate(min_value(0), max_value(100))]
    pub pilihan_ganda_komplek: i32,
    #[serde(default)]
    #[validate(min_value(0), max_value(100))]
    pub menjodohkan: i32,
    #[serde(default)]
    #[validate(min_value(0), max_value(100))]
    pub isian_singkat: i32,
    #[serde(default)]
    #[validate(min_value(0), max_value(100))]
    pub listening: i32,
    #[serde(default)]
    #[validate(min_value(0), max_value(100))]
    pub esay: i32,
    #[serde(default)]
    #[validate(min_value(0), max_value(100))]
    pub mengurutkan: i32,
    #[serde(default)]
    #[validate(min_value(0), max_value(100))]
    pub benar_salah: i32,
    #[serde(default)]
    #[validate(min_value(0), max_value(100))]
    pub setuju_tidak: i32,
}

impl From<BankWeightsInput> for BankWeights {
    fn from(w: BankWeightsInput) -> Self {
        Self {
            pilihan_ganda: w.pilihan_ganda,
            pilihan_ganda_komplek: w.pilihan_ganda_komplek,
            menjodohkan: w.menjodohkan,
            isian_singkat: w.isian_singkat,
            listening: w.listening,
            esay: w.esay,
            mengurutkan: w.mengurutkan,
            benar_salah: w.benar_salah,
            setuju_tidak: w.setuju_tidak,
        }
    }
}

#[laravel::input]
#[validate(authenticated)]
pub struct SaveQuestionBank {
    #[transform(uppercase)]
    #[validate(required, max_length(100))]
    pub code: String,
    #[validate(required, exists(Subject::id, filter = Subject::deleted_at.is_null()))]
    pub subject_id: Uuid,
    pub directory_id: Option<Uuid>,
    #[serde(default)]
    #[validate(min_value(0), max_value(500))]
    pub quota_pg: i32,
    #[validate(min_value(2), max_value(5))]
    pub option_count_pg: i8,
    #[serde(default)]
    #[validate(min_value(0), max_value(500))]
    pub quota_listening: i32,
    #[validate(min_value(2), max_value(5))]
    pub option_count_listening: i8,
    #[serde(default)]
    #[validate(min_value(0), max_value(500))]
    pub quota_essay: i32,
    #[serde(default)]
    #[validate(min_value(0), max_value(500))]
    pub quota_pg_complex: i32,
    #[serde(default)]
    #[validate(min_value(0), max_value(500))]
    pub quota_short_answer: i32,
    #[serde(default)]
    #[validate(min_value(0), max_value(500))]
    pub quota_matching: i32,
    #[serde(default)]
    #[validate(min_value(0), max_value(500))]
    pub quota_ordering: i32,
    #[serde(default)]
    #[validate(min_value(0), max_value(500))]
    pub quota_true_false: i32,
    #[serde(default)]
    #[validate(min_value(0), max_value(500))]
    pub quota_agree_disagree: i32,
    pub weights: BankWeightsInput,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ToggleLockInput {
    #[validate(max_length(100))]
    pub lock_key: Option<String>,
}

#[derive(Serialize)]
struct QuestionBankRowDto {
    id: Uuid,
    code: String,
    subject_id: Uuid,
    subject_code: String,
    subject_name: String,
    author_id: Uuid,
    author_name: String,
    directory_id: Uuid,
    directory_name: String,
    quota_pg: i32,
    option_count_pg: i8,
    quota_listening: i32,
    option_count_listening: i8,
    quota_essay: i32,
    quota_pg_complex: i32,
    quota_short_answer: i32,
    quota_matching: i32,
    quota_ordering: i32,
    quota_true_false: i32,
    quota_agree_disagree: i32,
    total_quota: i32,
    actual_count: usize,
    weights: BankWeights,
    is_locked: bool,
    lock_key: Option<String>,
}

pub async fn index(
    Authenticated(user): Authenticated<User>,
    Query(filters): Query<QuestionBankFilters>,
) -> laravel::Result<Page> {
    let mut query = QuestionBank::query()
        .filter(QuestionBank::deleted_at.is_null())
        .with((QuestionBank::subject, QuestionBank::author, QuestionBank::directory))
        .with_count(QuestionBank::questions.query(|q| q.filter(Question::deleted_at.is_null())));

    if user.role == UserRole::Guru {
        query = query.filter(QuestionBank::author_id.eq(user.id));
    }

    if let Some(subject_id) = filters.subject_id {
        query = query.filter(QuestionBank::subject_id.eq(subject_id));
    }

    if let Some(search) = filters.search.as_deref().map(str::trim).filter(|s| !s.is_empty()) {
        query = query.filter(QuestionBank::code.contains(search));
    }

    let banks = query
        .order_by(QuestionBank::created_at.desc())
        .paginate(15)
        .await?
        .with_query_string()
        .map(|b| {
            let total_quota = b.total_quota();
            let weights = BankWeights::from_value(&b.weights_json);
            QuestionBankRowDto {
                id: b.id,
                code: b.code.clone(),
                subject_id: b.subject_id,
                subject_code: b.subject.code.clone(),
                subject_name: b.subject.name.clone(),
                author_id: b.author_id,
                author_name: b.author.name.clone(),
                directory_id: b.directory_id,
                directory_name: b.directory.name.clone(),
                quota_pg: b.quota_pg,
                option_count_pg: b.option_count_pg,
                quota_listening: b.quota_listening,
                option_count_listening: b.option_count_listening,
                quota_essay: b.quota_essay,
                quota_pg_complex: b.quota_pg_complex,
                quota_short_answer: b.quota_short_answer,
                quota_matching: b.quota_matching,
                quota_ordering: b.quota_ordering,
                quota_true_false: b.quota_true_false,
                quota_agree_disagree: b.quota_agree_disagree,
                total_quota,
                actual_count: b.questions.count() as usize,
                weights,
                is_locked: b.is_locked,
                lock_key: b.lock_key.clone(),
            }
        });

    let subjects = Subject::query()
        .filter(Subject::deleted_at.is_null())
        .order_by(Subject::name.asc())
        .get()
        .await?;

    let mut dir_query = MediaDirectory::query().filter(MediaDirectory::deleted_at.is_null());
    if user.role == UserRole::Guru {
        dir_query = dir_query.filter(
            MediaDirectory::created_by.is_null() | MediaDirectory::created_by.eq(user.id),
        );
    }
    let directories = dir_query.order_by(MediaDirectory::name.asc()).get().await?;

    Ok(inertia::render(
        "BankSoal/Index",
        props! {
            banks => banks,
            subjects => subjects,
            directories => directories,
            filters => serde_json::json!({
                "search": filters.search.unwrap_or_default(),
                "subject_id": filters.subject_id.map(|id| id.to_string()).unwrap_or_default(),
            }),
        },
    ))
}

pub async fn store(
    Authenticated(user): Authenticated<User>,
    Valid(form): Valid<SaveQuestionBank>,
) -> laravel::Result<Redirect> {
    if QuestionBank::query()
        .filter(QuestionBank::deleted_at.is_null())
        .filter(QuestionBank::code.eq(&form.code))
        .exists()
        .await?
    {
        invalid!(code => "Kode bank soal sudah digunakan.");
    }

    let weights = BankWeights::from(form.weights);
    if weights.any_negative() {
        invalid!(weights => "Bobot tidak boleh bernilai negatif.");
    }

    let total_quota = form.quota_pg
        + form.quota_listening
        + form.quota_essay
        + form.quota_pg_complex
        + form.quota_short_answer
        + form.quota_matching
        + form.quota_ordering
        + form.quota_true_false
        + form.quota_agree_disagree;

    if total_quota > 0 && weights.total() != 100 {
        invalid!(weights => format!("Total bobot soal harus tepat 100% (saat ini {}%).", weights.total()));
    }

    let directory_id = resolve_or_create_directory(&user, form.directory_id, &form.code).await?;

    let bank = create!(QuestionBank {
        code: &form.code,
        subject_id: form.subject_id,
        author_id: user.id,
        directory_id,
        quota_pg: form.quota_pg,
        option_count_pg: form.option_count_pg,
        quota_listening: form.quota_listening,
        option_count_listening: form.option_count_listening,
        quota_essay: form.quota_essay,
        quota_pg_complex: form.quota_pg_complex,
        quota_short_answer: form.quota_short_answer,
        quota_matching: form.quota_matching,
        quota_ordering: form.quota_ordering,
        quota_true_false: form.quota_true_false,
        quota_agree_disagree: form.quota_agree_disagree,
        weights_json: weights.to_value(),
        is_locked: false,
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "question_bank.create",
        "question_banks",
        Some(bank.id.to_string()),
        Some(serde_json::json!({ "code": bank.code })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Bank soal {} berhasil dibuat.", bank.code)))
}

pub async fn update(
    Authenticated(user): Authenticated<User>,
    mut bank: QuestionBank,
    Valid(form): Valid<SaveQuestionBank>,
) -> laravel::Result<Redirect> {
    user.authorize(QuestionBankPolicy::edit_questions, &bank).await?;

    if QuestionBank::query()
        .filter(QuestionBank::deleted_at.is_null())
        .filter(QuestionBank::code.eq(&form.code))
        .filter(QuestionBank::id.ne(bank.id))
        .exists()
        .await?
    {
        invalid!(code => "Kode bank soal sudah dipakai bank lain.");
    }

    let weights = BankWeights::from(form.weights);
    if weights.any_negative() {
        invalid!(weights => "Bobot tidak boleh bernilai negatif.");
    }

    let total_quota = form.quota_pg
        + form.quota_listening
        + form.quota_essay
        + form.quota_pg_complex
        + form.quota_short_answer
        + form.quota_matching
        + form.quota_ordering
        + form.quota_true_false
        + form.quota_agree_disagree;

    if total_quota > 0 && weights.total() != 100 {
        invalid!(weights => format!("Total bobot soal harus tepat 100% (saat ini {}%).", weights.total()));
    }

    let directory_id = resolve_or_create_directory(&user, form.directory_id, &form.code).await?;

    update!(bank {
        code: &form.code,
        subject_id: form.subject_id,
        directory_id,
        quota_pg: form.quota_pg,
        option_count_pg: form.option_count_pg,
        quota_listening: form.quota_listening,
        option_count_listening: form.option_count_listening,
        quota_essay: form.quota_essay,
        quota_pg_complex: form.quota_pg_complex,
        quota_short_answer: form.quota_short_answer,
        quota_matching: form.quota_matching,
        quota_ordering: form.quota_ordering,
        quota_true_false: form.quota_true_false,
        quota_agree_disagree: form.quota_agree_disagree,
        weights_json: weights.to_value(),
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "question_bank.update",
        "question_banks",
        Some(bank.id.to_string()),
        Some(serde_json::json!({ "code": bank.code })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Bank soal {} berhasil diperbarui.", bank.code)))
}

pub async fn toggle_lock(
    Authenticated(user): Authenticated<User>,
    mut bank: QuestionBank,
    Valid(form): Valid<ToggleLockInput>,
) -> laravel::Result<Redirect> {
    user.authorize(QuestionBankPolicy::toggle_lock, &bank).await?;

    let next_locked = !bank.is_locked;
    let next_lock_key = if next_locked {
        form.lock_key
            .map(|k| k.trim().to_owned())
            .filter(|k| !k.is_empty())
    } else {
        None
    };

    update!(bank {
        is_locked: next_locked,
        lock_key: next_lock_key,
        locked_by: if next_locked { Some(user.id) } else { None::<Uuid> },
    })
    .await?;

    let label = if next_locked { "dikunci" } else { "dibuka kuncinya" };
    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        if next_locked { "question_bank.lock" } else { "question_bank.unlock" },
        "question_banks",
        Some(bank.id.to_string()),
        Some(serde_json::json!({ "code": bank.code })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Bank soal {} berhasil {label}.", bank.code)))
}

pub async fn duplicate(
    Authenticated(user): Authenticated<User>,
    bank: QuestionBank,
) -> laravel::Result<Redirect> {
    user.authorize(QuestionBankPolicy::manage, &bank).await?;

    let source_questions = Question::query()
        .filter(Question::question_bank_id.eq(bank.id))
        .filter(Question::deleted_at.is_null())
        .with(Question::options.query(|opts| {
            opts.filter(QuestionOption::deleted_at.is_null())
                .order_by(QuestionOption::sort_order.asc())
        }))
        .order_by(Question::created_at.asc())
        .get()
        .await?;

    let suffix = str::random(4).to_ascii_uppercase();
    let base: String = bank.code.chars().take(80).collect();
    let new_code = format!("{base}-COPY-{suffix}");

    let cloned_id = db::transaction(async |_| {
        let cloned_bank = create!(QuestionBank {
            code: &new_code,
            subject_id: bank.subject_id,
            author_id: user.id,
            directory_id: bank.directory_id,
            quota_pg: bank.quota_pg,
            option_count_pg: bank.option_count_pg,
            quota_listening: bank.quota_listening,
            option_count_listening: bank.option_count_listening,
            quota_essay: bank.quota_essay,
            quota_pg_complex: bank.quota_pg_complex,
            quota_short_answer: bank.quota_short_answer,
            quota_matching: bank.quota_matching,
            quota_ordering: bank.quota_ordering,
            quota_true_false: bank.quota_true_false,
            quota_agree_disagree: bank.quota_agree_disagree,
            weights_json: bank.weights_json.clone(),
            is_locked: false,
            lock_key: None::<String>,
            locked_by: None::<Uuid>,
        })
        .await?;

        for q in &source_questions {
            let cloned_q = create!(Question {
                question_bank_id: cloned_bank.id,
                question_type: q.question_type,
                layout: q.layout,
                case_sensitive: q.case_sensitive,
                is_rtl: q.is_rtl,
                prompt_html: &q.prompt_html,
                reference_html: q.reference_html.clone(),
                audio_path: q.audio_path.clone(),
                max_audio_plays: q.max_audio_plays,
                direction: q.direction.clone(),
                analysis_json: q.analysis_json.clone(),
            })
            .await?;

            for opt in &q.options {
                create!(QuestionOption {
                    question_id: cloned_q.id,
                    sort_order: opt.sort_order,
                    option_html: &opt.option_html,
                    is_correct: opt.is_correct,
                    meta_json: opt.meta_json.clone(),
                })
                .await?;
            }
        }

        Ok::<_, laravel::Error>(cloned_bank.id)
    })
    .await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "question_bank.duplicate",
        "question_banks",
        Some(cloned_id.to_string()),
        Some(serde_json::json!({ "source_id": bank.id, "new_code": new_code })),
        None,
    )
    .await?;

    Ok(Redirect::back().with("status", format!("Bank soal diduplikasi menjadi {new_code}.")))
}

pub async fn destroy(
    Authenticated(user): Authenticated<User>,
    mut bank: QuestionBank,
) -> laravel::Result<Redirect> {
    user.authorize(QuestionBankPolicy::edit_questions, &bank).await?;

    let bank_id = bank.id;
    let code = bank.code.clone();
    let now = laravel::now();

    let questions = Question::query()
        .filter(Question::question_bank_id.eq(bank_id))
        .filter(Question::deleted_at.is_null())
        .get()
        .await?;
    let question_ids: Vec<Uuid> = questions.into_iter().map(|q| q.id).collect();

    db::transaction(async |_| {
        if !question_ids.is_empty() {
            update!(QuestionOption::query().filter(QuestionOption::question_id.is_in(&question_ids)) {
                deleted_at: Some(now.clone()),
                deleted_by: Some(user.id),
            })
            .await?;

            update!(Question::query().filter(Question::question_bank_id.eq(bank_id)) {
                deleted_at: Some(now.clone()),
                deleted_by: Some(user.id),
            })
            .await?;
        }

        update!(bank {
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
        "question_bank.delete",
        "question_banks",
        Some(bank_id.to_string()),
        Some(serde_json::json!({ "code": code })),
        None,
    )
    .await?;

    Ok(Redirect::to("/question-banks").with("status", "Bank soal berhasil dihapus."))
}

async fn resolve_or_create_directory(
    user: &User,
    requested_id: Option<Uuid>,
    code: &str,
) -> laravel::Result<Uuid> {
    if let Some(dir_id) = requested_id {
        let dir = MediaDirectory::find_or_fail(dir_id).await?;
        if dir.deleted_at.is_some() {
            invalid!(directory_id => "Direktori media tidak aktif.");
        }
        return Ok(dir.id);
    }

    let base_slug = slugify_directory(code);
    let slug_exists = MediaDirectory::query()
        .filter(MediaDirectory::slug.eq(&base_slug))
        .exists()
        .await?;
    let final_slug = if slug_exists {
        format!("{}-{}", base_slug, str::random(4).to_ascii_lowercase())
    } else {
        base_slug
    };

    let created_dir = create!(MediaDirectory {
        name: format!("Media {code}"),
        slug: &final_slug,
        created_by: Some(user.id),
    })
    .await?;

    Ok(created_dir.id)
}
