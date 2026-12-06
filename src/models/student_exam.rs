use laravel::model::{BelongsTo, HasMany, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::{Dates, Timestamp};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::models::{ExamSchedule, Question, Student};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum StudentExamStatus {
    #[default]
    Standby,
    Progress,
    Finished,
}

impl StudentExamStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Standby => "standby",
            Self::Progress => "progress",
            Self::Finished => "finished",
        }
    }
}

#[model]
pub struct StudentExam {
    pub id: Uuid,
    pub student_id: Uuid,
    pub schedule_id: Uuid,
    pub started_at: Option<Timestamp>,
    pub finished_at: Option<Timestamp>,
    #[default]
    pub remaining_seconds: i32,
    #[default]
    pub extra_minutes: i32,
    #[default]
    pub status: StudentExamStatus,
    #[default]
    pub tab_leave_count: i32,
    pub last_heartbeat_at: Option<Timestamp>,
    pub client_ip: Option<String>,
    pub client_browser: Option<String>,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub student: BelongsTo<Student>,
    #[belongs_to(foreign_key = "schedule_id")]
    pub schedule: BelongsTo<ExamSchedule>,
    #[has_many(foreign_key = "student_exam_id")]
    pub answers: HasMany<StudentAnswer>,
}

impl StudentExam {
    pub fn remaining_from(
        duration_seconds: i32,
        extra_minutes: i32,
        started_at: Option<Timestamp>,
        now: Timestamp,
    ) -> i32 {
        let budget = (duration_seconds + extra_minutes * 60).max(0);
        let Some(started) = started_at else {
            return budget;
        };
        let elapsed = started.diff_in_seconds(&now).max(0) as i32;
        (budget - elapsed).max(0)
    }

    pub fn compute_remaining_seconds(&self, schedule: &ExamSchedule, now: Timestamp) -> i32 {
        if self.status == StudentExamStatus::Finished {
            return 0;
        }
        Self::remaining_from(
            schedule.duration_seconds,
            self.extra_minutes,
            self.started_at,
            now,
        )
    }

    pub fn elapsed_minutes(&self, now: Timestamp) -> i32 {
        let Some(started) = self.started_at else {
            return 0;
        };
        (started.diff_in_seconds(&now).max(0) / 60) as i32
    }
}

#[model]
pub struct StudentAnswer {
    pub id: Uuid,
    pub student_exam_id: Uuid,
    pub question_bank_id: Uuid,
    pub question_id: Uuid,
    pub student_id: Uuid,
    pub schedule_id: Uuid,
    #[default]
    pub display_order: i32,
    pub option_order_json: Option<Value>,
    pub answer_payload: Option<String>,
    #[default]
    pub is_doubtful: bool,
    #[default]
    pub is_correct: bool,
    #[default]
    pub is_answered: bool,
    #[default]
    pub audio_play_count: i32,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "question_id")]
    pub question: BelongsTo<Question>,
}
