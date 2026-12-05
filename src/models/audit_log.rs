use laravel::model::{create, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

#[model]
pub struct AuditLog {
    pub id: i64,
    pub actor_id: Option<Uuid>,
    pub actor_role: String,
    pub action: String,
    pub target_type: String,
    pub target_id: Option<String>,
    pub metadata: Option<Value>,
    pub ip_address: Option<String>,
    #[default]
    pub created_at: Timestamp,
}

impl AuditLog {
    pub async fn record(
        actor_id: Option<Uuid>,
        actor_role: impl Into<String>,
        action: impl Into<String>,
        target_type: impl Into<String>,
        target_id: Option<String>,
        metadata: Option<Value>,
        ip_address: Option<String>,
    ) -> laravel::Result<Self> {
        create!(Self {
            actor_id,
            actor_role: actor_role.into(),
            action: action.into(),
            target_type: target_type.into(),
            target_id,
            metadata,
            ip_address,
            created_at: laravel::now(),
        })
        .await
    }
}
