use std::sync::{Arc, Mutex};

use app::models::{
    BankWeights, ExamEvent, ExamResult, ExamSchedule, ExamScheduleStatus, ExamToken, Group,
    GroupMember, MediaDirectory, Question, QuestionBank, QuestionOption, Student, StudentExam,
    StudentExamStatus, Subject, User, question_layout, question_type,
};
use laravel::model::create;
use laravel::testing::prelude::*;

fn extract_path_and_query(full_url: &str) -> String {
    if let Some(pos) = full_url.find("/downloads/") {
        full_url[pos..].to_owned()
    } else {
        full_url.to_owned()
    }
}

#[laravel::test]
async fn global_responses_include_baseline_security_headers(
    app: Application,
) -> laravel::Result<()> {
    for path in ["/exam/login", "/login", "/api/version"] {
        app.get(path)
            .await
            .assert_ok()
            .assert_header("x-content-type-options", "nosniff")
            .assert_header("x-frame-options", "SAMEORIGIN")
            .assert_header("referrer-policy", "strict-origin-when-cross-origin")
            .assert_header(
                "permissions-policy",
                "camera=(), microphone=(), geolocation=()",
            );
    }

    Ok(())
}

#[laravel::test]
async fn exam_token_brute_force_is_rate_limited(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let subject = Subject::factory().create().await?;
    let dir = MediaDirectory::factory().create().await?;

    let bank = create!(QuestionBank {
        code: "BANK-SEC-RATE",
        subject_id: subject.id,
        author_id: admin.id,
        directory_id: dir.id,
        quota_pg: 1,
        option_count_pg: 2,
        weights_json: BankWeights {
            pilihan_ganda: 100,
            ..Default::default()
        }
        .to_value(),
    })
    .await?;

    let q = create!(Question {
        question_bank_id: bank.id,
        question_type: question_type::PG,
        layout: question_layout::STANDARD,
        prompt_html: "<p>Soal rate limit?</p>",
    })
    .await?;
    create!(QuestionOption {
        question_id: q.id,
        sort_order: 0,
        option_html: "Benar",
        is_correct: true,
    })
    .await?;

    let student = Student::factory().create().await?;
    let group = Group::factory().create().await?;
    create!(GroupMember {
        group_id: group.id,
        student_id: student.id,
    })
    .await?;

    let schedule = create!(ExamSchedule::factory() {
        alias: "RATE-TOKEN-TEST",
        status: ExamScheduleStatus::Active,
        active_session: 1,
        require_token: true,
        seb_required: false,
    })
    .await?;
    schedule.question_banks().sync(&[bank.id]).await?;
    schedule.groups().sync(&[group.id]).await?;

    let _token = ExamToken::release_new(admin.id, 900).await?;

    let login = app
        .post("/exam/login")
        .form([
            ("exam_number", student.exam_number.as_str()),
            ("password", "123456"),
        ])
        .await;
    login.assert_redirect_to("/exam");

    let start_url = format!("/api/exam/schedules/{}/start", schedule.id);
    for _ in 0..15 {
        app.post(&start_url)
            .with_cookies_from(&login)
            .json(json!({ "token": "WRONG1" }))
            .await
            .assert_invalid(&["token"]);
    }

    app.post(&start_url)
        .with_cookies_from(&login)
        .json(json!({ "token": "WRONG1" }))
        .await
        .assert_status(429);

    Ok(())
}

#[laravel::test]
async fn guru_event_ledger_and_excel_exclude_other_teachers_subjects(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let guru_a = User::factory().guru().create().await?;
    let guru_b = User::factory().guru().create().await?;
    let subject_a = Subject::factory().create().await?;
    let subject_b = Subject::factory().create().await?;
    let dir = MediaDirectory::factory().create().await?;

    let bank_a = create!(QuestionBank {
        code: "BANK-GURU-A",
        subject_id: subject_a.id,
        author_id: guru_a.id,
        directory_id: dir.id,
        weights_json: BankWeights {
            pilihan_ganda: 100,
            ..Default::default()
        }
        .to_value(),
    })
    .await?;

    let bank_b = create!(QuestionBank {
        code: "BANK-GURU-B",
        subject_id: subject_b.id,
        author_id: guru_b.id,
        directory_id: dir.id,
        weights_json: BankWeights {
            pilihan_ganda: 100,
            ..Default::default()
        }
        .to_value(),
    })
    .await?;

    let event = ExamEvent::factory().create().await?;
    let sched_a = create!(ExamSchedule::factory() {
        alias: "JADWAL-MAPEL-A",
        event_id: Some(event.id),
        status: ExamScheduleStatus::Active,
        active_session: 1,
    })
    .await?;
    sched_a.question_banks().sync(&[bank_a.id]).await?;

    let sched_b = create!(ExamSchedule::factory() {
        alias: "JADWAL-MAPEL-B",
        event_id: Some(event.id),
        status: ExamScheduleStatus::Active,
        active_session: 1,
    })
    .await?;
    sched_b.question_banks().sync(&[bank_b.id]).await?;

    let student = Student::factory().create().await?;
    let se_a = create!(StudentExam {
        student_id: student.id,
        schedule_id: sched_a.id,
        status: StudentExamStatus::Finished,
        remaining_seconds: 0,
    })
    .await?;
    let se_b = create!(StudentExam {
        student_id: student.id,
        schedule_id: sched_b.id,
        status: StudentExamStatus::Finished,
        remaining_seconds: 0,
    })
    .await?;

    create!(ExamResult {
        student_exam_id: se_a.id,
        question_bank_id: bank_a.id,
        student_id: student.id,
        schedule_id: sched_a.id,
        total_score: 88.0,
    })
    .await?;
    create!(ExamResult {
        student_exam_id: se_b.id,
        question_bank_id: bank_b.id,
        student_id: student.id,
        schedule_id: sched_b.id,
        total_score: 55.0,
    })
    .await?;

    let ledger_url = Arc::new(Mutex::new(String::new()));
    let ledger_ref = Arc::clone(&ledger_url);

    app.get(format!("/reports/events/{}/ledger", event.id))
        .acting_as(&guru_a)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Reports/EventLedger")
        .satisfies("columns", |cols: Vec<serde_json::Value>| {
            cols.len() == 1 && cols[0]["label"] == "JADWAL-MAPEL-A"
        })
        .satisfies("rows", |rows: Vec<serde_json::Value>| {
            rows.len() == 1
                && rows[0]["scores"]
                    .as_array()
                    .is_some_and(|s| s.len() == 1 && s[0] == 88.0)
        })
        .satisfies("exports.ledger_excel_url", {
            let r = Arc::clone(&ledger_ref);
            move |u: String| {
                *r.lock().expect("lock") = u;
                true
            }
        });

    let signed_excel_url = ledger_url.lock().expect("lock").clone();
    let excel_res = app
        .get(extract_path_and_query(&signed_excel_url))
        .acting_as(&guru_a)
        .await;
    excel_res.assert_ok();
    assert!(excel_res.text().starts_with("PK"));

    app.get(format!("/reports/events/{}/ledger", event.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Reports/EventLedger")
        .satisfies("columns", |cols: Vec<serde_json::Value>| cols.len() == 2);

    Ok(())
}
