use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{auth, dashboard, exam_auth, exam_portal, settings};
use crate::http::middleware::roles::{ensure_active_staff, require_admin, require_student_page};

pub fn routes(route: &mut Router) {
    route.redirect("/", "/exam/login");

    route.middleware(RedirectIfAuthenticated).group(|route| {
        route.get("/login", auth::show_login);
        route.post("/login", auth::login);
    });

    route
        .middleware((Authenticate, ensure_active_staff))
        .group(|route| {
            route.post("/logout", auth::logout);
            route.get("/dashboard", dashboard::show);

            route.middleware(require_admin).group(|route| {
                route.get("/settings/school-profile", settings::show_school_profile);
                route.post("/settings/school-profile", settings::update_school_profile);
                route.post("/settings/exam", settings::update_exam_settings);
            });
        });

    route.get("/exam/login", exam_auth::show_login);
    route.post("/exam/login", exam_auth::login);

    route.middleware(require_student_page).group(|route| {
        route.get("/exam", exam_portal::index);
        route.post("/exam/logout", exam_auth::logout);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
