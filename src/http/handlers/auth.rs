use laravel::auth::Auth;
use laravel::hash::Password;
use laravel::inertia::{self, Inertia, Page};
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::handlers::dashboard;
use crate::models::{AuditLog, User};

#[laravel::input]
#[validate(anyone)]
pub struct StaffLoginInput {
    #[transform(lowercase)]
    #[validate(required, email)]
    pub email: String,
    #[validate(required)]
    pub password: Password,
    #[serde(default)]
    pub remember: bool,
}

#[laravel::auth::page(login)]
pub async fn show_login() -> Page {
    inertia::render("Auth/StaffLogin", ())
}

pub async fn login(auth: Auth<User>, input: ValidRequest<StaffLoginInput>) -> laravel::Result<Redirect> {
    let limit = Limit::per_minute(5);
    let rate_key = format!("staff-login:{}|{}", input.email, input.request().ip());
    rate_limit::check(&rate_key, limit).await??;

    let Some(user) = auth.validate(&input.email, &input.password).await? else {
        rate_limit::hit(&rate_key, limit).await?;
        invalid!(email => "Email atau kata sandi tidak valid.");
    };

    if !user.is_active || user.deleted_at.is_some() {
        invalid!(email => "Akun staf Anda sedang dinonaktifkan. Hubungi Administrator.");
    }

    let ip = input.request().ip().to_string();
    auth.login(&user).remember(input.remember).await?;
    rate_limit::clear(&rate_key).await?;

    AuditLog::record(
        Some(user.id),
        user.role.as_str(),
        "staff.login",
        "users",
        Some(user.id.to_string()),
        None,
        Some(ip),
    )
    .await?;

    Ok(Redirect::intended(dashboard::show, ()))
}

pub async fn logout(auth: Auth<User>, inertia: Inertia) -> laravel::Result<Redirect> {
    auth.logout().await?;
    inertia.clear_history();

    Ok(Redirect::to("/login"))
}
