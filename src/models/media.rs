use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;

use crate::models::{User, UserRole};

#[model]
pub struct MediaDirectory {
    pub id: Uuid,
    pub name: String,
    pub slug: String,
    pub created_by: Option<Uuid>,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many(foreign_key = "directory_id")]
    pub files: HasMany<MediaFile>,
}

#[model]
pub struct MediaFile {
    pub id: Uuid,
    pub directory_id: Uuid,
    pub filename: String,
    pub relative_path: String,
    pub mime_type: String,
    pub extension: String,
    #[default]
    pub size_bytes: i64,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to(foreign_key = "directory_id")]
    pub directory: BelongsTo<MediaDirectory>,
}

pub struct MediaDirectoryPolicy;

#[policy]
impl MediaDirectoryPolicy {
    pub fn manage(user: &User, dir: &MediaDirectory) -> bool {
        if !user.is_active || user.deleted_at.is_some() {
            return false;
        }
        user.role == UserRole::Admin
            || (user.role == UserRole::Guru
                && (dir.created_by.is_none() || dir.created_by == Some(user.id)))
    }
}

#[factory(MediaDirectory)]
pub struct MediaDirectoryFactory;

impl MediaDirectoryFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<MediaDirectory> {
        let suffix = fake.unique().number(1000..=999_999);
        create!(MediaDirectory {
            name: format!("Direktori {suffix}"),
            slug: format!("dir-{suffix}"),
            created_by: None::<Uuid>,
        })
    }
}
