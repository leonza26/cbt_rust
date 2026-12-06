use laravel::model::{
    BelongsTo, BelongsToMany, Faker, HasMany, IntoCreate, create, factory, model,
};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{ExamEvent, Group, QuestionBank, StudentExam};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ExamScheduleStatus {
    #[default]
    Inactive,
    Active,
    Finished,
}

impl ExamScheduleStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Inactive => "inactive",
            Self::Active => "active",
            Self::Finished => "finished",
        }
    }
}

#[model]
pub struct ExamSchedule {
    pub id: Uuid,
    pub alias: String,
    pub event_id: Option<Uuid>,
    pub exam_date: civil::Date,
    pub start_time: civil::Time,
    pub duration_seconds: i32,
    #[default]
    pub min_test_minutes: i32,
    #[default]
    pub status: ExamScheduleStatus,
    #[default]
    pub active_session: i8,
    #[default]
    pub view_result: bool,
    #[default]
    pub shuffle_questions: bool,
    #[default]
    pub shuffle_options: bool,
    #[default]
    pub require_token: bool,
    #[default]
    pub max_tab_leaves: i8,
    #[default]
    pub seb_required: bool,
    pub seb_browser_key: Option<String>,
    pub question_type_order: Option<Value>,
    pub session_started_at: Option<Value>,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "event_id")]
    pub event: BelongsTo<Option<ExamEvent>>,
    #[belongs_to_many(
        table = "schedule_question_banks",
        foreign_join_key = "schedule_id",
        related_join_key = "question_bank_id"
    )]
    pub question_banks: BelongsToMany<QuestionBank>,
    #[belongs_to_many(
        table = "schedule_groups",
        foreign_join_key = "schedule_id",
        related_join_key = "group_id"
    )]
    pub groups: BelongsToMany<Group>,
    #[has_many(foreign_key = "schedule_id")]
    pub student_exams: HasMany<StudentExam>,
}

#[factory(ExamSchedule)]
pub struct ExamScheduleFactory;

impl ExamScheduleFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ExamSchedule> {
        let code = fake.unique().number(100..=99_999);
        let today = laravel::time::today();
        let time = civil::Time::constant(7, 30, 0, 0);
        create!(ExamSchedule {
            alias: format!("UJIAN-{code}"),
            event_id: None::<Uuid>,
            exam_date: today,
            start_time: time,
            duration_seconds: 5400,
            min_test_minutes: 0,
            status: ExamScheduleStatus::Inactive,
            active_session: 1,
            view_result: false,
            shuffle_questions: true,
            shuffle_options: true,
            require_token: true,
            max_tab_leaves: 3,
            seb_required: false,
            seb_browser_key: None::<String>,
            question_type_order: None::<Value>,
            session_started_at: None::<Value>,
        })
    }
}
