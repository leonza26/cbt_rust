use laravel::model::model;
use laravel::str::Uuid;
use laravel::time::Timestamp;

#[model]
pub struct ExamToken {
    pub id: Uuid,
    pub token: String,
    #[default]
    pub is_released: bool,
    pub expires_at: Option<Timestamp>,
    pub released_by: Option<Uuid>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl ExamToken {
    pub async fn latest_released() -> laravel::Result<Option<Self>> {
        Self::query()
            .filter(Self::is_released.eq(true))
            .order_by(Self::updated_at.desc())
            .first()
            .await
    }
}
