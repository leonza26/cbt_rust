use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::PreventRequestForgery;
use laravel::prelude::*;

use crate::http::handlers::{
    adaptive_banks, auth, dashboard, exam_auth, exam_portal, groups, master_references, media,
    question_banks, questions, settings, students, subjects, users,
};
use crate::http::middleware::roles::{
    ensure_active_staff, require_admin, require_guru_or_admin, require_proktor_or_admin,
    require_student_page,
};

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
            route.get("/account/password", users::show_password_form);
            route.post("/account/password", users::update_own_password);

            route.middleware(require_admin).group(|route| {
                route.get("/settings/school-profile", settings::show_school_profile);
                route.post("/settings/school-profile", settings::update_school_profile);
                route.post("/settings/exam", settings::update_exam_settings);

                route.get("/master/references", master_references::index);
                route.post("/religions", master_references::store_religion);
                route.put("/religions/{religion}", master_references::update_religion);
                route.delete("/religions/{religion}", master_references::destroy_religion);
                route.post("/departments", master_references::store_department);
                route.put("/departments/{department}", master_references::update_department);
                route.delete("/departments/{department}", master_references::destroy_department);

                route.get("/subjects", subjects::index);
                route.post("/subjects", subjects::store);
                route.post("/subjects/import", subjects::import_excel);
                route.post("/subjects/bulk-delete", subjects::bulk_delete);
                route.put("/subjects/{subject}", subjects::update);
                route.delete("/subjects/{subject}", subjects::destroy);

                route.post("/groups", groups::store);
                route.put("/groups/{group}", groups::update);
                route.delete("/groups/{group}", groups::destroy);
                route.post("/groups/{group}/members", groups::add_members);
                route.delete("/groups/{group}/members/{student}", groups::remove_member);
                route.post("/groups/{group}/members/import", groups::import_members);

                route.get("/users", users::index);
                route.post("/users", users::store);
                route.post("/users/import", users::import_excel);
                route.post("/users/bulk-delete", users::bulk_delete);
                route.put("/users/{user}", users::update);
                route.post("/users/{user}/toggle-active", users::toggle_active);
                route.post("/users/{user}/reset-password", users::reset_password);
                route.delete("/users/{user}", users::destroy);

                route.post("/students", students::store);
                route.post("/students/import", students::import_excel);
                route.post("/students/bulk-delete", students::bulk_delete);
                route.put("/students/{student}", students::update);
                route.delete("/students/{student}", students::destroy);
            });

            route.middleware(require_proktor_or_admin).group(|route| {
                route.get("/groups", groups::index);
                route.get("/students", students::index);
                route.get("/students/cards", students::cards);
                route.post("/students/{student}/unblock", students::unblock);
                route.post("/students/{student}/suspend", students::suspend);
                route.post("/students/{student}/toggle-antiblock", students::toggle_antiblock);
                route.post("/students/reset-login", students::reset_login);
            });

            route.middleware(require_guru_or_admin).group(|route| {
                route.get("/media", media::index);
                route.get("/media/directories/{media_directory}/files.json", media::directory_files_json);
                route.post("/media/directories", media::store_directory);
                route.delete("/media/directories/{media_directory}", media::destroy_directory);
                route.post("/media/files", media::upload_file);
                route.delete("/media/files/{media_file}", media::destroy_file);

                route.get("/question-banks", question_banks::index);
                route.post("/question-banks", question_banks::store);
                route.put("/question-banks/{question_bank}", question_banks::update);
                route.delete("/question-banks/{question_bank}", question_banks::destroy);
                route.post("/question-banks/{question_bank}/toggle-lock", question_banks::toggle_lock);
                route.post("/question-banks/{question_bank}/duplicate", question_banks::duplicate);

                route.get("/question-banks/{question_bank}/questions", questions::editor);
                route.post("/question-banks/{question_bank}/questions", questions::store);
                route.put("/question-banks/{question_bank}/questions/{question}", questions::update);
                route.delete("/question-banks/{question_bank}/questions/{question}", questions::destroy);
                route.post("/question-banks/{question_bank}/import-preview", questions::import_preview);
                route.post("/question-banks/{question_bank}/import-commit", questions::import_commit);

                route.get("/adaptive-banks", adaptive_banks::index);
                route.post("/adaptive-banks", adaptive_banks::store);
                route.put("/adaptive-banks/{adaptive_question_bank}", adaptive_banks::update);
                route.delete("/adaptive-banks/{adaptive_question_bank}", adaptive_banks::destroy);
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
