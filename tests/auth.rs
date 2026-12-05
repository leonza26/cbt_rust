use app::http::guards::STUDENT_COOKIE;
use app::models::{Student, User};
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn staff_can_log_in_and_access_dashboard(app: Application) -> laravel::Result<()> {
    let admin = create!(User::factory().admin() {
        password: "password",
    })
    .await?;

    let login = app
        .post("/login")
        .form([("email", admin.email.as_str()), ("password", "password")])
        .await;

    login
        .assert_redirect_to("/dashboard")
        .assert_authenticated_as(&admin);

    app.get("/dashboard")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Dashboard")
        .has("stats")
        .has("authUser");

    app.post("/logout")
        .with_cookies_from(&login)
        .await
        .assert_redirect_to("/login")
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn staff_login_rejects_wrong_password_and_inactive_users(
    app: Application,
) -> laravel::Result<()> {
    let active_user = User::factory().guru().create().await?;
    let inactive_user = User::factory().admin().inactive().create().await?;

    app.post("/login")
        .form([("email", active_user.email.as_str()), ("password", "wrongpass")])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    app.post("/login")
        .form([
            ("email", inactive_user.email.as_str()),
            ("password", "password"),
        ])
        .await
        .assert_invalid(&["email"])
        .assert_guest();

    Ok(())
}

#[laravel::test]
async fn only_admin_can_access_school_profile_settings(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let proktor = User::factory().proktor().create().await?;
    let guru = User::factory().guru().create().await?;

    app.get("/settings/school-profile")
        .await
        .assert_redirect_to("/login");

    app.get("/settings/school-profile")
        .acting_as(&proktor)
        .await
        .assert_forbidden();

    app.get("/settings/school-profile")
        .acting_as(&guru)
        .await
        .assert_forbidden();

    app.get("/settings/school-profile")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Settings/SchoolProfile")
        .has("profile")
        .has("examGlobal");

    Ok(())
}

#[laravel::test]
async fn student_auth_enforces_single_device_block_status_and_logout(
    app: Application,
) -> laravel::Result<()> {
    app.get("/exam")
        .await
        .assert_redirect_to("/exam/login");

    let student = Student::factory().create().await?;

    let login = app
        .post("/exam/login")
        .form([
            ("exam_number", student.exam_number.as_str()),
            ("password", "123456"),
        ])
        .await;

    login
        .assert_redirect_to("/exam")
        .assert_cookie_present(STUDENT_COOKIE);

    let reloaded = Student::find_or_fail(student.id).await?;
    assert!(reloaded.session_token_hash.is_some());

    // Device kedua ditolak selama sesi perangkat pertama masih aktif.
    app.post("/exam/login")
        .form([
            ("exam_number", student.exam_number.as_str()),
            ("password", "123456"),
        ])
        .await
        .assert_invalid(&["exam_number"]);

    app.get("/exam")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Exam/Portal")
        .has("student")
        .has("welcomeMessage");

    let logout = app
        .post("/exam/logout")
        .with_cookies_from(&login)
        .await;

    logout
        .assert_redirect_to("/exam/login")
        .assert_cookie_expired(STUDENT_COOKIE);

    let after_logout = Student::find_or_fail(student.id).await?;
    assert!(after_logout.session_token_hash.is_none());

    // Peserta terblokir ditolak masuk.
    let suspended = Student::factory().suspended("Pindah tab 3/3").create().await?;
    app.post("/exam/login")
        .form([
            ("exam_number", suspended.exam_number.as_str()),
            ("password", "123456"),
        ])
        .await
        .assert_invalid(&["exam_number"]);

    Ok(())
}
