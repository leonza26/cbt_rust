use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::Subject;

#[model]
pub struct AdaptiveQuestionBank {
    pub id: Uuid,
    pub subject_id: Uuid,
    pub code: String,
    pub name: String,
    #[default]
    pub max_pg: i32,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub subject: BelongsTo<Subject>,
}

#[factory(AdaptiveQuestionBank)]
pub struct AdaptiveQuestionBankFactory;

impl AdaptiveQuestionBankFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<AdaptiveQuestionBank> {
        let suffix = fake.unique().number(1000..=999_999);
        create!(AdaptiveQuestionBank {
            subject: Subject::factory(),
            code: format!("ADP-{suffix}"),
            name: format!("Bank Adaptif {suffix}"),
            max_pg: 40,
        })
    }
}
