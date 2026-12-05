use laravel::model::model;
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::{Timestamp, civil};
use serde::{Deserialize, Serialize};
use serde_json::Value;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum ExamScheduleStatus {
    #[default]
    Inactive,
    Active,
    Finished,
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
}
