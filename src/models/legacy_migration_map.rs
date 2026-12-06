use laravel::model::model;
use laravel::time::Timestamp;

#[model]
pub struct LegacyMigrationMap {
    pub id: i64,
    pub entity_type: String,
    pub legacy_id: String,
    pub new_id: String,
    pub checksum: Option<String>,
    #[default]
    pub migrated_at: Timestamp,
}
