use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{QuestionBank, Student, StudentAnswer, User};

#[model]
pub struct EssayGrade {
    pub id: Uuid,
    pub question_bank_id: Uuid,
    pub student_id: Uuid,
    pub student_answer_id: Uuid,
    pub corrected_by: Uuid,
    pub point: f64,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "question_bank_id")]
    pub question_bank: BelongsTo<QuestionBank>,
    #[belongs_to]
    pub student: BelongsTo<Student>,
    #[belongs_to(foreign_key = "student_answer_id")]
    pub student_answer: BelongsTo<StudentAnswer>,
    #[belongs_to(foreign_key = "corrected_by")]
    pub corrector: BelongsTo<User>,
}

#[model]
pub struct ArgumentGrade {
    pub id: Uuid,
    pub question_bank_id: Uuid,
    pub student_id: Uuid,
    pub student_answer_id: Uuid,
    pub corrected_by: Uuid,
    pub point: f64,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "question_bank_id")]
    pub question_bank: BelongsTo<QuestionBank>,
    #[belongs_to]
    pub student: BelongsTo<Student>,
    #[belongs_to(foreign_key = "student_answer_id")]
    pub student_answer: BelongsTo<StudentAnswer>,
    #[belongs_to(foreign_key = "corrected_by")]
    pub corrector: BelongsTo<User>,
}
