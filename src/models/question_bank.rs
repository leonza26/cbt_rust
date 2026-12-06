use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{MediaDirectory, Question, Subject, User, UserRole};

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct BankWeights {
    pub pilihan_ganda: i32,
    pub pilihan_ganda_komplek: i32,
    pub menjodohkan: i32,
    pub isian_singkat: i32,
    pub listening: i32,
    pub esay: i32,
    pub mengurutkan: i32,
    pub benar_salah: i32,
    pub setuju_tidak: i32,
}

impl Default for BankWeights {
    fn default() -> Self {
        Self {
            pilihan_ganda: 100,
            pilihan_ganda_komplek: 0,
            menjodohkan: 0,
            isian_singkat: 0,
            listening: 0,
            esay: 0,
            mengurutkan: 0,
            benar_salah: 0,
            setuju_tidak: 0,
        }
    }
}

impl BankWeights {
    pub fn total(&self) -> i32 {
        self.pilihan_ganda
            + self.pilihan_ganda_komplek
            + self.menjodohkan
            + self.isian_singkat
            + self.listening
            + self.esay
            + self.mengurutkan
            + self.benar_salah
            + self.setuju_tidak
    }

    pub fn any_negative(&self) -> bool {
        [
            self.pilihan_ganda,
            self.pilihan_ganda_komplek,
            self.menjodohkan,
            self.isian_singkat,
            self.listening,
            self.esay,
            self.mengurutkan,
            self.benar_salah,
            self.setuju_tidak,
        ]
        .into_iter()
        .any(|w| w < 0)
    }

    pub fn from_value(value: &Value) -> Self {
        serde_json::from_value(value.clone()).unwrap_or_default()
    }

    pub fn to_value(&self) -> Value {
        serde_json::to_value(self).unwrap_or_else(|_| serde_json::json!({}))
    }
}

#[model]
pub struct QuestionBank {
    pub id: Uuid,
    pub code: String,
    pub subject_id: Uuid,
    pub author_id: Uuid,
    pub directory_id: Uuid,
    #[default]
    pub quota_pg: i32,
    #[default]
    pub option_count_pg: i8,
    #[default]
    pub quota_listening: i32,
    #[default]
    pub option_count_listening: i8,
    #[default]
    pub quota_essay: i32,
    #[default]
    pub quota_pg_complex: i32,
    #[default]
    pub quota_short_answer: i32,
    #[default]
    pub quota_matching: i32,
    #[default]
    pub quota_ordering: i32,
    #[default]
    pub quota_true_false: i32,
    #[default]
    pub quota_agree_disagree: i32,
    pub weights_json: Value,
    #[default]
    pub is_locked: bool,
    pub lock_key: Option<String>,
    pub locked_by: Option<Uuid>,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub subject: BelongsTo<Subject>,
    #[belongs_to(foreign_key = "author_id")]
    pub author: BelongsTo<User>,
    #[belongs_to(foreign_key = "directory_id")]
    pub directory: BelongsTo<MediaDirectory>,
    #[has_many(foreign_key = "question_bank_id")]
    pub questions: HasMany<Question>,
}

impl QuestionBank {
    pub fn total_quota(&self) -> i32 {
        self.quota_pg
            + self.quota_listening
            + self.quota_essay
            + self.quota_pg_complex
            + self.quota_short_answer
            + self.quota_matching
            + self.quota_ordering
            + self.quota_true_false
            + self.quota_agree_disagree
    }
}

pub struct QuestionBankPolicy;

#[policy]
impl QuestionBankPolicy {
    pub fn manage(user: &User, bank: &QuestionBank) -> bool {
        if !user.is_active || user.deleted_at.is_some() || bank.deleted_at.is_some() {
            return false;
        }
        user.role == UserRole::Admin
            || (user.role == UserRole::Guru && bank.author_id == user.id)
    }

    pub fn edit_questions(user: &User, bank: &QuestionBank) -> bool {
        Self::manage(user, bank) && !bank.is_locked
    }

    pub fn toggle_lock(user: &User, bank: &QuestionBank) -> bool {
        Self::manage(user, bank)
    }
}

#[factory(QuestionBank)]
pub struct QuestionBankFactory;

impl QuestionBankFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<QuestionBank> {
        let suffix = fake.unique().number(1000..=999_999);
        create!(QuestionBank {
            code: format!("BANK-{suffix}"),
            subject: Subject::factory(),
            author: User::factory(),
            directory: MediaDirectory::factory(),
            quota_pg: 40,
            option_count_pg: 4,
            quota_listening: 0,
            option_count_listening: 4,
            quota_essay: 0,
            quota_pg_complex: 0,
            quota_short_answer: 0,
            quota_matching: 0,
            quota_ordering: 0,
            quota_true_false: 0,
            quota_agree_disagree: 0,
            weights_json: BankWeights::default().to_value(),
            is_locked: false,
            lock_key: None::<String>,
            locked_by: None::<Uuid>,
        })
    }
}
