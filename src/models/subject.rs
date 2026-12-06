use laravel::model::{BelongsTo, BelongsToMany, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{Department, Religion, User};

#[model]
pub struct Subject {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    #[default]
    pub all_departments: bool,
    pub religion_id: Option<Uuid>,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub religion: BelongsTo<Option<Religion>>,
    #[belongs_to_many(
        table = "subject_departments",
        foreign_join_key = "subject_id",
        related_join_key = "department_id"
    )]
    pub departments: BelongsToMany<Department>,
    #[belongs_to_many(
        table = "subject_correctors",
        foreign_join_key = "subject_id",
        related_join_key = "user_id"
    )]
    pub correctors: BelongsToMany<User>,
}

#[factory(Subject)]
pub struct SubjectFactory;

impl SubjectFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Subject> {
        let suffix = fake.unique().number(1000..=999_999);
        create!(Subject {
            code: format!("MP-{suffix}"),
            name: format!("Mata Pelajaran {suffix}"),
            all_departments: true,
            religion_id: None::<Uuid>,
        })
    }
}
