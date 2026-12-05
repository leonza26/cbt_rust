use laravel::auth::Authenticatable;
use laravel::crypt::Encrypted;
use laravel::hash::PasswordHash;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Department, Religion};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StudentStatus {
    #[default]
    Active,
    Suspended,
}

#[model]
pub struct Student {
    pub id: Uuid,
    pub exam_number: String,
    pub name: String,
    #[default]
    pub session_number: i32,
    pub religion_id: Uuid,
    pub department_id: Uuid,
    #[serde(skip)]
    pub password_hash: PasswordHash,
    #[serde(skip)]
    pub card_password_encrypted: Option<Encrypted<String>>,
    #[serde(skip)]
    pub session_token_hash: Option<String>,
    #[default]
    pub status: StudentStatus,
    pub block_reason: Option<String>,
    #[default]
    pub antiblock: bool,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub religion: BelongsTo<Religion>,
    #[belongs_to]
    pub department: BelongsTo<Department>,
}

impl Authenticatable for Student {
    type Id = Uuid;

    const LOGIN_FIELD: &'static str = "exam_number";

    fn auth_id(&self) -> Self::Id {
        self.id
    }

    fn auth_password(&self) -> Option<&PasswordHash> {
        Some(&self.password_hash)
    }

    fn remember_token(&self) -> Option<&str> {
        None
    }
}

#[factory(Student)]
pub struct StudentFactory;

impl StudentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Student> {
        let code = fake.unique().number(10_000..=999_999);
        create!(Student {
            exam_number: format!("2026-{code}"),
            name: fake.name(),
            session_number: 1,
            religion: Religion::factory(),
            department: Department::factory(),
            password_hash: "123456",
            card_password_encrypted: "123456",
            status: StudentStatus::Active,
            antiblock: false,
        })
    }

    pub fn suspended(self, reason: impl Into<String>) -> Self {
        let reason = reason.into();
        self.state(move |student, _| {
            student
                .status(StudentStatus::Suspended)
                .block_reason(Some(reason.clone()))
        })
    }

    pub fn with_session_hash(self, token_hash: impl Into<String>) -> Self {
        let token_hash = token_hash.into();
        self.state(move |student, _| student.session_token_hash(Some(token_hash.clone())))
    }
}
