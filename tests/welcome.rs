use laravel::testing::prelude::*;

#[laravel::test]
async fn root_redirects_to_exam_login_and_renders(app: Application) -> laravel::Result<()> {
    app.get("/")
        .await
        .assert_redirect_to("/exam/login");

    app.get("/exam/login")
        .await
        .assert_ok()
        .assert_inertia()
        .component("Auth/ExamLogin")
        .has("school")
        .has("appName");

    Ok(())
}
