use laravel::auth::policy;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::Serialize;

use crate::models::User;

#[model]
pub struct SchoolProfile {
    pub id: Uuid,
    pub school_name: String,
    #[default]
    pub education_level: String,
    pub npsn_nsm: Option<String>,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub headmaster_name: Option<String>,
    pub headmaster_nip: Option<String>,
    pub logo_path: Option<String>,
    pub letterhead_line_1: Option<String>,
    pub letterhead_line_2: Option<String>,
    #[default]
    pub active_academic_year: String,
    #[default]
    pub is_active: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize)]
pub struct SchoolSummary {
    pub school_name: String,
    pub education_level: String,
    pub logo_path: Option<String>,
    pub active_academic_year: String,
    pub letterhead_line_1: Option<String>,
    pub letterhead_line_2: Option<String>,
}

impl Default for SchoolSummary {
    fn default() -> Self {
        Self {
            school_name: "MA Diniyah Puteri Pekanbaru".to_owned(),
            education_level: "MA".to_owned(),
            logo_path: None,
            active_academic_year: "2026/2027".to_owned(),
            letterhead_line_1: Some("YAYASAN PENDIDIKAN ISLAM DINIYAH PUTERI".to_owned()),
            letterhead_line_2: Some("MADRASAH ALIYAH DINIYAH PUTERI PEKANBARU".to_owned()),
        }
    }
}

impl From<SchoolProfile> for SchoolSummary {
    fn from(profile: SchoolProfile) -> Self {
        Self {
            school_name: profile.school_name,
            education_level: profile.education_level,
            logo_path: profile.logo_path,
            active_academic_year: profile.active_academic_year,
            letterhead_line_1: profile.letterhead_line_1,
            letterhead_line_2: profile.letterhead_line_2,
        }
    }
}

impl SchoolProfile {
    pub async fn active() -> laravel::Result<Option<Self>> {
        if let Some(profile) = Self::query()
            .filter(Self::is_active.eq(true))
            .order_by(Self::updated_at.desc())
            .first()
            .await?
        {
            return Ok(Some(profile));
        }

        Self::query().order_by(Self::created_at.asc()).first().await
    }

    pub async fn active_summary() -> laravel::Result<SchoolSummary> {
        Ok(Self::active().await?.map(SchoolSummary::from).unwrap_or_default())
    }
}

pub struct SchoolProfilePolicy;

#[policy]
impl SchoolProfilePolicy {
    pub fn view(user: &User) -> bool {
        user.role.can_proctor() && user.is_active && user.deleted_at.is_none()
    }

    pub fn update(user: &User) -> bool {
        user.role.is_admin() && user.is_active && user.deleted_at.is_none()
    }
}

#[factory(SchoolProfile)]
pub struct SchoolProfileFactory;

impl SchoolProfileFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<SchoolProfile> {
        create!(SchoolProfile {
            school_name: format!("MA {}", fake.company()),
            education_level: "MA",
            active_academic_year: "2026/2027",
            is_active: true,
        })
    }
}
