use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{ExamSchedule, QuestionBank, Student, StudentExam};

#[model]
pub struct ExamResult {
    pub id: Uuid,
    pub student_exam_id: Uuid,
    pub question_bank_id: Uuid,
    pub student_id: Uuid,
    pub schedule_id: Uuid,
    #[default]
    pub pg_correct: i32,
    #[default]
    pub pg_wrong: i32,
    #[default]
    pub pg_complex_correct: i32,
    #[default]
    pub pg_complex_wrong: i32,
    #[default]
    pub listening_correct: i32,
    #[default]
    pub listening_wrong: i32,
    #[default]
    pub short_answer_correct: i32,
    #[default]
    pub short_answer_wrong: i32,
    #[default]
    pub matching_correct: i32,
    #[default]
    pub matching_wrong: i32,
    #[default]
    pub ordering_correct: i32,
    #[default]
    pub ordering_wrong: i32,
    #[default]
    pub true_false_correct: i32,
    #[default]
    pub true_false_wrong: i32,
    #[default]
    pub essay_score: f64,
    #[default]
    pub argument_score: f64,
    #[default]
    pub unanswered_count: i32,
    #[default]
    pub total_score: f64,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "student_exam_id")]
    pub student_exam: BelongsTo<StudentExam>,
    #[belongs_to(foreign_key = "question_bank_id")]
    pub question_bank: BelongsTo<QuestionBank>,
    #[belongs_to]
    pub student: BelongsTo<Student>,
    #[belongs_to(foreign_key = "schedule_id")]
    pub schedule: BelongsTo<ExamSchedule>,
}
