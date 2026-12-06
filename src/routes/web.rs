use laravel::auth::{Authenticate, RedirectIfAuthenticated};
use laravel::http::middleware::{PreventRequestForgery, ValidateSignature};
use laravel::prelude::*;

use crate::http::handlers::{
    adaptive_banks, auth, dashboard, downloads, exam_auth, exam_events, exam_portal,
    exam_runtime, exam_schedules, grading, groups, master_references, media, proktor,
    question_banks, questions, reports, settings, students, subjects, system, users,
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

                route.get("/events", exam_events::index);
                route.post("/events", exam_events::store);
                route.put("/events/{exam_event}", exam_events::update);
                route.delete("/events/{exam_event}", exam_events::destroy);

                route.post("/schedules", exam_schedules::store);
                route.put("/schedules/{exam_schedule}", exam_schedules::update);
                route.delete("/schedules/{exam_schedule}", exam_schedules::destroy);

                route.get("/system/backups", system::backups_index);
                route.post("/system/backups", system::create_backup);
                route.post("/system/backups/restore", system::restore_backup);
                route.delete("/system/backups/{system_backup}", system::destroy_backup);
                route.get("/system/audit-logs", system::audit_logs_index);
                route
                    .get("/downloads/system/backups/{system_backup}", downloads::system_backup_file)
                    .middleware(ValidateSignature);
            });

            route.get("/reports", reports::index);
            route.get("/reports/schedules/{exam_schedule}", reports::schedule_results);
            route.get("/reports/events/{exam_event}/ledger", reports::event_ledger);
            route.get("/reports/question-banks/{question_bank}/analysis", reports::item_analysis);
            route
                .get("/downloads/reports/results/{exam_schedule}/excel", downloads::schedule_results_excel)
                .middleware(ValidateSignature);
            route
                .get("/downloads/reports/capaian/{exam_schedule}/{question_bank}/excel", downloads::schedule_capaian_excel)
                .middleware(ValidateSignature);
            route
                .get("/downloads/reports/ledger/{exam_event}/excel", downloads::event_ledger_excel)
                .middleware(ValidateSignature);

            route.middleware(require_proktor_or_admin).group(|route| {
                route.get("/groups", groups::index);
                route.get("/students", students::index);
                route.get("/students/cards", students::cards);
                route.post("/students/{student}/unblock", students::unblock);
                route.post("/students/{student}/suspend", students::suspend);
                route.post("/students/{student}/toggle-antiblock", students::toggle_antiblock);
                route.post("/students/reset-login", students::reset_login);

                route.get("/schedules", exam_schedules::index);
                route.post("/schedules/{exam_schedule}/status", exam_schedules::toggle_status);
                route.post("/schedules/{exam_schedule}/session", exam_schedules::change_session);
                route.get("/schedules/{exam_schedule}/sessions", exam_schedules::sessions);
                route.post(
                    "/schedules/{exam_schedule}/sessions/assign",
                    exam_schedules::assign_session_students,
                );
                route.post(
                    "/schedules/{exam_schedule}/sessions/sync-default",
                    exam_schedules::sync_default_sessions,
                );
                route.post(
                    "/schedules/{exam_schedule}/sessions/import",
                    exam_schedules::import_sessions_excel,
                );

                route.get("/proktor/monitor", proktor::monitor);
                route.get("/proktor/schedules/{exam_schedule}/snapshot.json", proktor::snapshot);
                route.get("/proktor/schedules/{exam_schedule}/stream", proktor::stream);
                route.get("/proktor/schedules/{exam_schedule}/attendance", proktor::attendance);
                route.post("/proktor/tokens/release", proktor::release_token);
                route.post("/proktor/tokens/revoke", proktor::revoke_token);
                route.post("/proktor/student-exams/{student_exam}/extra-time", proktor::add_extra_time);
                route.post("/proktor/student-exams/{student_exam}/force-finish", proktor::force_finish);
                route.post("/proktor/student-exams/{student_exam}/reset", proktor::reset_exam);
                route.post("/proktor/students/bulk-unblock", proktor::bulk_unblock);

                route
                    .get("/downloads/reports/absensi/{exam_schedule}/pdf", downloads::schedule_absensi_pdf)
                    .middleware(ValidateSignature);
                route
                    .get("/downloads/reports/berita-acara/{exam_event}/pdf", downloads::event_berita_acara_pdf)
                    .middleware(ValidateSignature);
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

                route.get("/grading", grading::index);
                route.get("/grading/banks/{question_bank}", grading::show);
                route.post("/grading/answers/{student_answer}", grading::save_grade);
                route.post("/grading/banks/{question_bank}/import-excel", grading::import_excel);
                route
                    .get("/downloads/grading/essays/{question_bank}/template", downloads::essay_template)
                    .middleware(ValidateSignature);
            });
        });

    route.get("/exam/login", exam_auth::show_login);
    route.post("/exam/login", exam_auth::login);

    route.middleware(require_student_page).group(|route| {
        route.get("/exam", exam_portal::index);
        route.post("/exam/logout", exam_auth::logout);
        route.get("/exam/schedules/{exam_schedule}/take", exam_runtime::take);
        route.get("/exam/schedules/{exam_schedule}/result", exam_runtime::result);

        route.post("/api/exam/schedules/{exam_schedule}/start", exam_runtime::start);
        route.post("/api/exam/answers", exam_runtime::save_answers);
        route.post("/api/exam/audio-play", exam_runtime::record_audio_play);
        route.post("/api/exam/heartbeat", exam_runtime::heartbeat);
        route.post("/api/exam/leave-counter", exam_runtime::leave_counter);
        route.post("/api/exam/finish", exam_runtime::finish);
    });

    route
        .fallback(async || laravel::abort(404))
        .without_middleware::<PreventRequestForgery>();
}
