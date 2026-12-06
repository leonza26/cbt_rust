use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Student;

#[model]
pub struct Group {
    pub id: Uuid,
    pub parent_id: Option<Uuid>,
    pub name: String,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[model]
pub struct GroupMember {
    pub id: Uuid,
    pub group_id: Uuid,
    pub student_id: Uuid,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub group: BelongsTo<Group>,
    #[belongs_to]
    pub student: BelongsTo<Student>,
}

#[factory(Group)]
pub struct GroupFactory;

impl GroupFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Group> {
        let suffix = fake.unique().number(1000..=999_999);
        create!(Group {
            parent_id: None::<Uuid>,
            name: format!("Kelas {suffix}"),
        })
    }
}
