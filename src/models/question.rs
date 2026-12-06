use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::QuestionBank;

/// Konstanta tipe soal mengikuti skema legacy `SoalConstant.php` (1..=9).
pub mod question_type {
    pub const PG: i8 = 1;
    pub const ESSAY: i8 = 2;
    pub const LISTENING: i8 = 3;
    pub const PG_COMPLEX: i8 = 4;
    pub const MATCHING: i8 = 5;
    pub const SHORT_ANSWER: i8 = 6;
    pub const ORDERING: i8 = 7;
    pub const TRUE_FALSE: i8 = 8;
    pub const AGREE_DISAGREE: i8 = 9;

    pub fn is_valid(kind: i8) -> bool {
        (1..=9).contains(&kind)
    }

    pub fn label(kind: i8) -> &'static str {
        match kind {
            PG => "Pilihan Ganda",
            ESSAY => "Esai / Uraian",
            LISTENING => "Listening Audio",
            PG_COMPLEX => "PG Kompleks",
            MATCHING => "Menjodohkan",
            SHORT_ANSWER => "Isian Singkat",
            ORDERING => "Mengurutkan",
            TRUE_FALSE => "Benar / Salah",
            AGREE_DISAGREE => "Setuju / Tidak + Argumen",
            _ => "Tidak Diketahui",
        }
    }
}

/// Konstanta layout tampilan soal mengikuti skema legacy (1..=4).
pub mod question_layout {
    pub const STANDARD: i8 = 1;
    pub const TWO_COLUMNS: i8 = 2;
    pub const TABLE: i8 = 3;
    pub const LEFT_RIGHT: i8 = 4;

    pub fn is_valid(layout: i8) -> bool {
        (1..=4).contains(&layout)
    }
}

#[model]
pub struct Question {
    pub id: Uuid,
    pub question_bank_id: Uuid,
    pub question_type: i8,
    #[default]
    pub layout: i8,
    #[default]
    pub case_sensitive: bool,
    #[default]
    pub is_rtl: bool,
    pub prompt_html: String,
    pub reference_html: Option<String>,
    pub audio_path: Option<String>,
    #[default]
    pub max_audio_plays: i8,
    pub direction: Option<String>,
    pub analysis_json: Option<String>,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "question_bank_id")]
    pub question_bank: BelongsTo<QuestionBank>,
    #[has_many(foreign_key = "question_id")]
    pub options: HasMany<QuestionOption>,
}

#[model]
pub struct QuestionOption {
    pub id: Uuid,
    pub question_id: Uuid,
    #[default]
    pub sort_order: i32,
    pub option_html: String,
    #[default]
    pub is_correct: bool,
    pub meta_json: Option<Value>,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "question_id")]
    pub question: BelongsTo<Question>,
}

#[factory(Question)]
pub struct QuestionFactory;

impl QuestionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Question> {
        let idx = fake.unique().number(1..=99_999);
        create!(Question {
            question_bank: QuestionBank::factory(),
            question_type: question_type::PG,
            layout: question_layout::STANDARD,
            case_sensitive: false,
            is_rtl: false,
            prompt_html: format!("<p>Contoh pertanyaan nomor {idx}?</p>"),
            reference_html: None::<String>,
            audio_path: None::<String>,
            max_audio_plays: 0,
            direction: Some("ltr".to_owned()),
            analysis_json: None::<String>,
        })
    }
}
