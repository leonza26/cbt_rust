use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct Religion {
    pub id: Uuid,
    pub code: String,
    pub name: String,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[factory(Religion)]
pub struct ReligionFactory;

impl ReligionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Religion> {
        let suffix = fake.unique().number(1000..=999_999);
        create!(Religion {
            code: format!("REL-{suffix}"),
            name: format!("Agama {suffix}"),
        })
    }
}
