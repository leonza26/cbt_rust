use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct Department {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Department)]
pub struct DepartmentFactory;

impl DepartmentFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Department> {
        let suffix = fake.unique().number(1000..=999_999);
        create!(Department {
            code: format!("JUR-{suffix}"),
            name: format!("Jurusan {suffix}"),
        })
    }
}
