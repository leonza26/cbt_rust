use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::ExamSchedule;

#[model]
pub struct ExamEvent {
    pub id: Uuid,
    pub name: String,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "event_id")]
    pub schedules: HasMany<ExamSchedule>,
}

#[factory(ExamEvent)]
pub struct ExamEventFactory;

impl ExamEventFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ExamEvent> {
        let suffix = fake.unique().number(100..=99_999);
        create!(ExamEvent {
            name: format!("Penilaian Akhir Semester {suffix}"),
        })
    }
}
