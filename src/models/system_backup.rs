use laravel::model::{BelongsTo, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde_json::Value;

use crate::models::User;

#[model]
pub struct SystemBackup {
    pub id: i64,
    pub filename: String,
    pub app_version: String,
    pub backup_type: String,
    pub status: String,
    pub detail: Option<Value>,
    pub created_by: Option<Uuid>,
    #[default]
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "created_by")]
    pub creator: BelongsTo<Option<User>>,
}
