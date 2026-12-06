use laravel::model::{create, model, update};
use laravel::str::Uuid;
use laravel::time::{Dates, Timestamp, ToSpan};

const TOKEN_CHARSET: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";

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

    pub async fn active_valid() -> laravel::Result<Option<Self>> {
        let Some(token) = Self::latest_released().await? else {
            return Ok(None);
        };

        if token.expires_at.is_some_and(|exp| exp.is_past()) {
            return Ok(None);
        }

        Ok(Some(token))
    }

    pub fn generate_code() -> String {
        (0..6)
            .map(|_| {
                let idx = rand::random_range(0..TOKEN_CHARSET.len());
                TOKEN_CHARSET[idx] as char
            })
            .collect()
    }

    pub async fn release_new(actor_id: Uuid, ttl_seconds: u32) -> laravel::Result<Self> {
        update!(Self::query().filter(Self::is_released.eq(true)) {
            is_released: false,
        })
        .await?;

        let code = Self::generate_code();
        let expires_at = laravel::now()
            .plus((ttl_seconds.max(60) as i64).seconds())
            .timestamp();

        create!(Self {
            token: &code,
            is_released: true,
            expires_at: Some(expires_at),
            released_by: Some(actor_id),
        })
        .await
    }

    pub async fn revoke_all() -> laravel::Result<()> {
        update!(Self::query().filter(Self::is_released.eq(true)) {
            is_released: false,
        })
        .await?;
        Ok(())
    }
}
