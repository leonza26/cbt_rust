use laravel::auth::{Authenticatable, RememberToken, policy};
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::*;
use laravel::str::Uuid;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    Admin,
    Proktor,
    #[default]
    Guru,
}

impl UserRole {
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Admin => "admin",
            Self::Proktor => "proktor",
            Self::Guru => "guru",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Admin => "Admin",
            Self::Proktor => "Proktor",
            Self::Guru => "Guru Mapel",
        }
    }

    pub const fn is_admin(self) -> bool {
        matches!(self, Self::Admin)
    }

    pub const fn can_proctor(self) -> bool {
        matches!(self, Self::Admin | Self::Proktor)
    }

    pub const fn can_author(self) -> bool {
        matches!(self, Self::Admin | Self::Guru)
    }
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub email_verified_at: Option<Timestamp>,
    #[serde(skip)]
    pub password: PasswordHash,
    #[default]
    pub role: UserRole,
    #[default]
    pub is_active: bool,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    pub deleted_by: Option<Uuid>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

#[derive(Clone, Debug, Serialize)]
pub struct AuthUserDto {
    pub id: Uuid,
    pub name: String,
    pub email: String,
    pub role: UserRole,
}

impl From<&User> for AuthUserDto {
    fn from(user: &User) -> Self {
        Self {
            id: user.id,
            name: user.name.clone(),
            email: user.email.clone(),
            role: user.role,
        }
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn view_any(user: &User) -> bool {
        user.role.is_admin() && user.is_active && user.deleted_at.is_none()
    }

    pub fn manage(user: &User) -> bool {
        user.role.is_admin() && user.is_active && user.deleted_at.is_none()
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            name: fake.name(),
            email: fake.unique().email(),
            email_verified_at: laravel::now(),
            password: "password",
            role: UserRole::Guru,
            is_active: true,
        })
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.role(UserRole::Admin))
    }

    pub fn proktor(self) -> Self {
        self.state(|user, _| user.role(UserRole::Proktor))
    }

    pub fn guru(self) -> Self {
        self.state(|user, _| user.role(UserRole::Guru))
    }

    pub fn inactive(self) -> Self {
        self.state(|user, _| user.is_active(false))
    }
}
