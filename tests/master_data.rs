use app::models::{Department, Group, Religion, Student, Subject, User};
use laravel::testing::prelude::*;

#[laravel::test]
async fn admin_can_manage_master_data_and_student_cards(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let guru = User::factory().guru().create().await?;

    // Religions & Departments
    app.post("/religions")
        .acting_as(&admin)
        .form([("code", "ISLAM"), ("name", "Islam")])
        .await
        .assert_redirect();

    app.post("/departments")
        .acting_as(&admin)
        .form([("code", "XII-IPA"), ("name", "XII Ilmu Pengetahuan Alam")])
        .await
        .assert_redirect();

    let religion = Religion::query()
        .filter(Religion::code.eq("ISLAM"))
        .first()
        .await?
        .expect("religion created");
    let department = Department::query()
        .filter(Department::code.eq("XII-IPA"))
        .first()
        .await?
        .expect("department created");

    // Subjects with department & corrector pivot sync
    app.post("/subjects")
        .acting_as(&admin)
        .json(json!({
            "code": "ARB-12",
            "name": "Bahasa Arab XII",
            "all_departments": false,
            "religion_id": religion.id,
            "department_ids": [department.id],
            "corrector_ids": [guru.id],
        }))
        .await
        .assert_redirect();

    let subject = Subject::query()
        .filter(Subject::code.eq("ARB-12"))
        .first()
        .await?
        .expect("subject created");
    app.assert_database_has(
        "subject_correctors",
        json!({
            "subject_id": subject.id.to_string(),
            "user_id": guru.id.to_string(),
        }),
    )
    .await;

    // Students + encrypted card password
    app.post("/students")
        .acting_as(&admin)
        .json(json!({
            "exam_number": "2026-XII-099",
            "name": "Fatimah Az-Zahra",
            "session_number": 1,
            "religion_id": religion.id,
            "department_id": department.id,
            "password": "ujian2026",
            "antiblock": false,
        }))
        .await
        .assert_redirect();

    let student = Student::query()
        .filter(Student::exam_number.eq("2026-XII-099"))
        .first()
        .await?
        .expect("student created");
    assert_eq!(
        student.card_password_encrypted.as_deref().map(String::as_str),
        Some("ujian2026")
    );

    // Groups & member assignment
    app.post("/groups")
        .acting_as(&admin)
        .json(json!({ "name": "Kelas XII IPA 1", "parent_id": null }))
        .await
        .assert_redirect();

    let group = Group::query()
        .filter(Group::name.eq("Kelas XII IPA 1"))
        .first()
        .await?
        .expect("group created");

    app.post(format!("/groups/{}/members", group.id))
        .acting_as(&admin)
        .json(json!({ "student_ids": [student.id] }))
        .await
        .assert_redirect();

    app.assert_database_has(
        "group_members",
        json!({
            "group_id": group.id.to_string(),
            "student_id": student.id.to_string(),
        }),
    )
    .await;

    // Staff Users
    app.post("/users")
        .acting_as(&admin)
        .json(json!({
            "name": "Ustadzah Nadia",
            "email": "nadia@diniyahcbt.sch.id",
            "password": "password123",
            "role": "guru",
        }))
        .await
        .assert_redirect();

    app.assert_database_has("users", json!({ "email": "nadia@diniyahcbt.sch.id" }))
        .await;

    // Student Cards A4 page
    app.get("/students/cards")
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Master/StudentCards")
        .has("cards");

    Ok(())
}

#[laravel::test]
async fn rbac_enforces_master_data_permissions_for_proktor_and_guru(
    app: Application,
) -> laravel::Result<()> {
    let proktor = User::factory().proktor().create().await?;
    let guru = User::factory().guru().create().await?;

    // Proktor can inspect students, groups, and print cards
    app.get("/students").acting_as(&proktor).await.assert_ok();
    app.get("/groups").acting_as(&proktor).await.assert_ok();
    app.get("/students/cards").acting_as(&proktor).await.assert_ok();

    // Proktor cannot manage admin-only master references, subjects, or staff users
    app.get("/master/references").acting_as(&proktor).await.assert_forbidden();
    app.get("/subjects").acting_as(&proktor).await.assert_forbidden();
    app.get("/users").acting_as(&proktor).await.assert_forbidden();

    // Guru is forbidden from all student/master/user pages
    app.get("/students").acting_as(&guru).await.assert_forbidden();
    app.get("/subjects").acting_as(&guru).await.assert_forbidden();
    app.get("/users").acting_as(&guru).await.assert_forbidden();

    Ok(())
}
