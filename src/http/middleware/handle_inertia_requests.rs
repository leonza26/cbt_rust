use laravel::inertia::{self, Props, props};
use laravel::prelude::*;

use crate::models::{AuthUserDto, SchoolProfile, User};

pub struct HandleInertiaRequests;

impl inertia::Middleware for HandleInertiaRequests {
    fn configure(&self, config: inertia::Config) -> inertia::Config {
        config.encrypt_history(true)
    }

    async fn share(&self, request: &Request) -> laravel::Result<Props> {
        let staff: Option<User> = request.user().await?;
        let auth_user = staff
            .as_ref()
            .filter(|user| user.is_active && user.deleted_at.is_none())
            .map(AuthUserDto::from);

        let school = SchoolProfile::active_summary().await?;
        let status = request
            .session()
            .ok()
            .and_then(|session| session.get::<String>("status"));

        Ok(props! {
            appName => "DiniyahCBT",
            authUser => auth_user,
            school => school,
            status => status,
        })
    }

    fn error_page(&self) -> Option<&str> {
        Some("Error")
    }
}
