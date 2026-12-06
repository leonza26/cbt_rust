use app::models::{
    ExamEvent, ExamSchedule, ExamScheduleStatus, ExamToken, Group, QuestionBank, Student, User,
};
use laravel::db;
use laravel::testing::prelude::*;

#[laravel::test]
async fn admin_and_proktor_can_manage_events_schedules_sessions_and_tokens(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let proktor = User::factory().proktor().create().await?;
    let bank = QuestionBank::factory().create().await?;
    let group = Group::factory().create().await?;
    let student = Student::factory().create().await?;

    // Admin creates Event
    app.post("/events")
        .acting_as(&admin)
        .json(json!({ "name": "PAS Ganjil 2026/2027" }))
        .await
        .assert_redirect();

    let event = ExamEvent::query()
        .filter(ExamEvent::name.eq("PAS Ganjil 2026/2027"))
        .first()
        .await?
        .expect("event created");

    // Validation rejects min_test_minutes > duration_minutes
    app.post("/schedules")
        .acting_as(&admin)
        .json(json!({
            "alias": "PAS-ERR",
            "event_id": event.id,
            "exam_date": "2026-12-07",
            "start_time": "08:00",
            "duration_minutes": 30,
            "min_test_minutes": 45,
            "active_session": 1,
            "max_tab_leaves": 3,
            "question_bank_ids": [bank.id],
            "group_ids": [group.id],
        }))
        .await
        .assert_invalid(&["min_test_minutes"]);

    // Admin creates Schedule with banks & groups
    app.post("/schedules")
        .acting_as(&admin)
        .json(json!({
            "alias": "PAS-MTK-1",
            "event_id": event.id,
            "exam_date": "2026-12-07",
            "start_time": "07:30",
            "duration_minutes": 90,
            "min_test_minutes": 15,
            "active_session": 1,
            "view_result": true,
            "shuffle_questions": true,
            "shuffle_options": true,
            "require_token": true,
            "max_tab_leaves": 3,
            "seb_required": false,
            "question_bank_ids": [bank.id],
            "group_ids": [group.id],
        }))
        .await
        .assert_redirect();

    let schedule = ExamSchedule::query()
        .filter(ExamSchedule::alias.eq("PAS-MTK-1"))
        .first()
        .await?
        .expect("schedule created");

    app.assert_database_has(
        "schedule_question_banks",
        json!({
            "schedule_id": schedule.id.to_string(),
            "question_bank_id": bank.id.to_string(),
        }),
    )
    .await;

    // Proktor toggles status to active and switches active session
    app.post(format!("/schedules/{}/status", schedule.id))
        .acting_as(&proktor)
        .json(json!({ "status": "active" }))
        .await
        .assert_redirect();

    app.post(format!("/schedules/{}/session", schedule.id))
        .acting_as(&proktor)
        .json(json!({ "active_session": 2 }))
        .await
        .assert_redirect();

    let updated = ExamSchedule::find_or_fail(schedule.id).await?;
    assert_eq!(updated.status, ExamScheduleStatus::Active);
    assert_eq!(updated.active_session, 2);

    // Proktor assigns student to Sesi 2
    app.post(format!("/schedules/{}/sessions/assign", schedule.id))
        .acting_as(&proktor)
        .json(json!({
            "session_number": 2,
            "student_ids": [student.id],
        }))
        .await
        .assert_redirect();

    let sched_id = schedule.id;
    let stu_id = student.id;
    let row = db::query!(
        "SELECT session_number FROM schedule_session_students WHERE schedule_id = {sched_id} AND student_id = {stu_id}"
    )
    .select_one_as::<i8>()
    .await?;
    assert_eq!(row, Some(2));

    // Proktor releases and revokes Token
    app.post("/proktor/tokens/release")
        .acting_as(&proktor)
        .await
        .assert_redirect();

    let active_token = ExamToken::active_valid().await?.expect("token released");
    assert_eq!(active_token.token.len(), 6);

    app.post("/proktor/tokens/revoke")
        .acting_as(&proktor)
        .await
        .assert_redirect();
    assert!(ExamToken::active_valid().await?.is_none());

    // Proktor opens monitor and attendance sheets
    app.get(format!("/proktor/monitor?schedule_id={}", schedule.id))
        .acting_as(&proktor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Proktor/Monitor");

    app.get(format!("/proktor/schedules/{}/attendance", schedule.id))
        .acting_as(&proktor)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Proktor/Attendance");

    Ok(())
}

#[laravel::test]
async fn rbac_restricts_schedule_creation_and_proctor_routes(
    app: Application,
) -> laravel::Result<()> {
    let proktor = User::factory().proktor().create().await?;
    let guru = User::factory().guru().create().await?;

    // Proktor cannot access Admin-only Events or create/delete schedules
    app.get("/events").acting_as(&proktor).await.assert_forbidden();
    app.post("/schedules")
        .acting_as(&proktor)
        .json(json!({}))
        .await
        .assert_forbidden();

    // Guru cannot access Events, Schedules, or Proktor monitor/tokens
    app.get("/events").acting_as(&guru).await.assert_forbidden();
    app.get("/schedules").acting_as(&guru).await.assert_forbidden();
    app.get("/proktor/monitor").acting_as(&guru).await.assert_forbidden();
    app.post("/proktor/tokens/release")
        .acting_as(&guru)
        .await
        .assert_forbidden();

    Ok(())
}
