use app::models::{
    BankWeights, ExamResult, ExamSchedule, ExamScheduleStatus, ExamToken, MediaDirectory,
    Question, QuestionBank, QuestionOption, Student, StudentAnswer, StudentExam,
    StudentExamStatus, StudentStatus, Subject, User, question_layout, question_type,
};
use laravel::model::{create, update};
use laravel::testing::prelude::*;

async fn seed_multi_type_bank(
    author: &User,
    subject: &Subject,
) -> laravel::Result<(QuestionBank, Vec<(Question, Vec<QuestionOption>)>)> {
    let dir = MediaDirectory::factory().create().await?;
    let bank = create!(QuestionBank {
        code: "BANK-RUNTIME-ALL",
        subject_id: subject.id,
        author_id: author.id,
        directory_id: dir.id,
        quota_pg: 0,
        option_count_pg: 4,
        quota_listening: 0,
        option_count_listening: 4,
        weights_json: BankWeights {
            pilihan_ganda: 20,
            pilihan_ganda_komplek: 15,
            menjodohkan: 15,
            isian_singkat: 15,
            listening: 15,
            mengurutkan: 10,
            benar_salah: 10,
            esay: 0,
            setuju_tidak: 0,
        }
        .to_value(),
    })
    .await?;

    let mut pairs = Vec::new();

    // 1. PG
    let q_pg = create!(Question {
        question_bank_id: bank.id,
        question_type: question_type::PG,
        layout: question_layout::STANDARD,
        prompt_html: "<p>Ibu kota Indonesia?</p>",
    })
    .await?;
    let pg_a = create!(QuestionOption {
        question_id: q_pg.id,
        sort_order: 0,
        option_html: "Jakarta",
        is_correct: true,
    })
    .await?;
    let pg_b = create!(QuestionOption {
        question_id: q_pg.id,
        sort_order: 1,
        option_html: "Bandung",
        is_correct: false,
    })
    .await?;
    pairs.push((q_pg, vec![pg_a, pg_b]));

    // 2. Essay
    let q_es = create!(Question {
        question_bank_id: bank.id,
        question_type: question_type::ESSAY,
        layout: question_layout::STANDARD,
        prompt_html: "<p>Jelaskan makna ikhlas.</p>",
        reference_html: Some("RAHASIA_RUBRIK_ESAI".to_owned()),
    })
    .await?;
    pairs.push((q_es, Vec::new()));

    // 3. Listening (limit 1 play)
    let q_li = create!(Question {
        question_bank_id: bank.id,
        question_type: question_type::LISTENING,
        layout: question_layout::STANDARD,
        prompt_html: "<p>Simak audio berikut.</p>",
        audio_path: Some("/media/demo/track1.mp3".to_owned()),
        max_audio_plays: 1,
    })
    .await?;
    let li_a = create!(QuestionOption {
        question_id: q_li.id,
        sort_order: 0,
        option_html: "Benar",
        is_correct: true,
    })
    .await?;
    let li_b = create!(QuestionOption {
        question_id: q_li.id,
        sort_order: 1,
        option_html: "Salah",
        is_correct: false,
    })
    .await?;
    pairs.push((q_li, vec![li_a, li_b]));

    // 4. PG Kompleks
    let q_kc = create!(Question {
        question_bank_id: bank.id,
        question_type: question_type::PG_COMPLEX,
        layout: question_layout::STANDARD,
        prompt_html: "<p>Pilih bilangan prima:</p>",
    })
    .await?;
    let kc_a = create!(QuestionOption {
        question_id: q_kc.id,
        sort_order: 0,
        option_html: "2",
        is_correct: true,
    })
    .await?;
    let kc_b = create!(QuestionOption {
        question_id: q_kc.id,
        sort_order: 1,
        option_html: "4",
        is_correct: false,
    })
    .await?;
    let kc_c = create!(QuestionOption {
        question_id: q_kc.id,
        sort_order: 2,
        option_html: "5",
        is_correct: true,
    })
    .await?;
    pairs.push((q_kc, vec![kc_a, kc_b, kc_c]));

    // 5. Menjodohkan
    let q_ma = create!(Question {
        question_bank_id: bank.id,
        question_type: question_type::MATCHING,
        layout: question_layout::LEFT_RIGHT,
        prompt_html: "<p>Pasangkan arti kata:</p>",
    })
    .await?;
    let ma_a = create!(QuestionOption {
        question_id: q_ma.id,
        sort_order: 0,
        option_html: "Qalam",
        is_correct: true,
        meta_json: Some(json!({ "pair": "Pena" })),
    })
    .await?;
    let ma_b = create!(QuestionOption {
        question_id: q_ma.id,
        sort_order: 1,
        option_html: "Kitab",
        is_correct: true,
        meta_json: Some(json!({ "pair": "Buku" })),
    })
    .await?;
    pairs.push((q_ma, vec![ma_a, ma_b]));

    // 6. Isian Singkat
    let q_sa = create!(Question {
        question_bank_id: bank.id,
        question_type: question_type::SHORT_ANSWER,
        layout: question_layout::STANDARD,
        case_sensitive: false,
        prompt_html: "<p>2 + 3 = ...</p>",
    })
    .await?;
    let sa_a = create!(QuestionOption {
        question_id: q_sa.id,
        sort_order: 0,
        option_html: "lima",
        is_correct: true,
    })
    .await?;
    pairs.push((q_sa, vec![sa_a]));

    // 7. Mengurutkan
    let q_or = create!(Question {
        question_bank_id: bank.id,
        question_type: question_type::ORDERING,
        layout: question_layout::STANDARD,
        prompt_html: "<p>Urutkan angka kecil ke besar:</p>",
    })
    .await?;
    let or_1 = create!(QuestionOption {
        question_id: q_or.id,
        sort_order: 0,
        option_html: "Satu",
        is_correct: true,
        meta_json: Some(json!({ "correct_order": 1 })),
    })
    .await?;
    let or_2 = create!(QuestionOption {
        question_id: q_or.id,
        sort_order: 1,
        option_html: "Dua",
        is_correct: true,
        meta_json: Some(json!({ "correct_order": 2 })),
    })
    .await?;
    pairs.push((q_or, vec![or_1, or_2]));

    // 8. Benar / Salah
    let q_tf = create!(Question {
        question_bank_id: bank.id,
        question_type: question_type::TRUE_FALSE,
        layout: question_layout::STANDARD,
        prompt_html: "<p>Matahari terbit di timur.</p>",
    })
    .await?;
    let tf_b = create!(QuestionOption {
        question_id: q_tf.id,
        sort_order: 0,
        option_html: "Benar",
        is_correct: true,
    })
    .await?;
    let tf_s = create!(QuestionOption {
        question_id: q_tf.id,
        sort_order: 1,
        option_html: "Salah",
        is_correct: false,
    })
    .await?;
    pairs.push((q_tf, vec![tf_b, tf_s]));

    // 9. Setuju / Tidak + Argumen
    let q_ag = create!(Question {
        question_bank_id: bank.id,
        question_type: question_type::AGREE_DISAGREE,
        layout: question_layout::STANDARD,
        prompt_html: "<p>Apakah belajar kelompok efektif?</p>",
    })
    .await?;
    let ag_s = create!(QuestionOption {
        question_id: q_ag.id,
        sort_order: 0,
        option_html: "Setuju",
        is_correct: true,
        meta_json: Some(json!({ "require_argument": true })),
    })
    .await?;
    let ag_t = create!(QuestionOption {
        question_id: q_ag.id,
        sort_order: 1,
        option_html: "Tidak Setuju",
        is_correct: false,
        meta_json: Some(json!({ "require_argument": true })),
    })
    .await?;
    pairs.push((q_ag, vec![ag_s, ag_t]));

    Ok((bank, pairs))
}

#[laravel::test]
async fn student_completes_9_type_exam_with_token_audio_limit_and_exact_scoring(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let subject = Subject::factory().create().await?;
    let (bank, q_pairs) = seed_multi_type_bank(&admin, &subject).await?;
    let student = Student::factory().create().await?;

    let schedule = create!(ExamSchedule::factory() {
        alias: "UJIAN-RUNTIME-9",
        status: ExamScheduleStatus::Active,
        active_session: 1,
        view_result: true,
        shuffle_questions: false,
        shuffle_options: false,
        require_token: true,
        min_test_minutes: 0,
        seb_required: true,
        seb_browser_key: None::<String>,
    })
    .await?;
    schedule.question_banks().sync(&[bank.id]).await?;

    let token = ExamToken::release_new(admin.id, 900).await?;

    let login = app
        .post("/exam/login")
        .form([
            ("exam_number", student.exam_number.as_str()),
            ("password", "123456"),
        ])
        .await;
    login.assert_redirect_to("/exam");

    // Non-SEB client rejected
    app.post(format!("/api/exam/schedules/{}/start", schedule.id))
        .with_cookies_from(&login)
        .header("user-agent", "Mozilla/5.0 Chrome/124.0")
        .json(json!({ "token": token.token }))
        .await
        .assert_forbidden();

    // SEB client with wrong token rejected
    app.post(format!("/api/exam/schedules/{}/start", schedule.id))
        .with_cookies_from(&login)
        .header("user-agent", "SEB/3.0 ExamBrowser")
        .json(json!({ "token": "SALAH1" }))
        .await
        .assert_invalid(&["token"]);

    // SEB client with valid token starts exam
    let start_res = app
        .post(format!("/api/exam/schedules/{}/start", schedule.id))
        .with_cookies_from(&login)
        .header("user-agent", "SEB/3.0 ExamBrowser")
        .json(json!({ "token": token.token }))
        .await;
    start_res.assert_ok();
    let student_exam_id: laravel::str::Uuid = start_res.json()["student_exam_id"]
        .as_str()
        .expect("student_exam_id")
        .parse()
        .expect("uuid");

    // /take renders cleanly WITHOUT leaking answer keys or essay rubric
    let take_res = app
        .get(format!("/exam/schedules/{}/take", schedule.id))
        .with_cookies_from(&login)
        .header("user-agent", "SEB/3.0 ExamBrowser")
        .await;
    take_res.assert_ok();
    let take_body = take_res.text();
    assert!(!take_body.contains("is_correct"));
    assert!(!take_body.contains("RAHASIA_RUBRIK_ESAI"));
    assert!(!take_body.contains("correct_order"));

    let ans_rows = StudentAnswer::query()
        .filter(StudentAnswer::student_exam_id.eq(student_exam_id))
        .order_by(StudentAnswer::display_order.asc())
        .get()
        .await?;
    assert_eq!(ans_rows.len(), 9);

    let answer_id_for = |q_idx: usize| -> laravel::str::Uuid {
        let qid = q_pairs[q_idx].0.id;
        ans_rows
            .iter()
            .find(|a| a.question_id == qid)
            .expect("answer row for question")
            .id
    };

    // Audio play limit: 1st allowed, 2nd rejected
    let listening_ans_id = answer_id_for(2);
    app.post("/api/exam/audio-play")
        .with_cookies_from(&login)
        .json(json!({ "student_answer_id": listening_ans_id }))
        .await
        .assert_ok();
    app.post("/api/exam/audio-play")
        .with_cookies_from(&login)
        .json(json!({ "student_answer_id": listening_ans_id }))
        .await
        .assert_invalid(&["student_answer_id"]);

    // Submit batch answers matching all 7 objective types + Essay + Agree/Disagree
    let batch_items = vec![
        json!({
            "student_answer_id": answer_id_for(0),
            "answer_payload": json!({ "option_id": q_pairs[0].1[0].id }).to_string(),
            "is_doubtful": false,
        }),
        json!({
            "student_answer_id": answer_id_for(1),
            "answer_payload": json!({ "text": "Niat tulus karena Allah." }).to_string(),
            "is_doubtful": false,
        }),
        json!({
            "student_answer_id": listening_ans_id,
            "answer_payload": json!({ "option_id": q_pairs[2].1[0].id }).to_string(),
            "is_doubtful": false,
        }),
        json!({
            "student_answer_id": answer_id_for(3),
            "answer_payload": json!({ "option_ids": [q_pairs[3].1[0].id, q_pairs[3].1[2].id] }).to_string(),
            "is_doubtful": false,
        }),
        json!({
            "student_answer_id": answer_id_for(4),
            "answer_payload": json!({
                "pairs": {
                    q_pairs[4].1[0].id.to_string(): "Pena",
                    q_pairs[4].1[1].id.to_string(): "Buku",
                }
            }).to_string(),
            "is_doubtful": false,
        }),
        json!({
            "student_answer_id": answer_id_for(5),
            "answer_payload": json!({ "text": "  LIMA " }).to_string(),
            "is_doubtful": false,
        }),
        json!({
            "student_answer_id": answer_id_for(6),
            "answer_payload": json!({ "order": [q_pairs[6].1[0].id, q_pairs[6].1[1].id] }).to_string(),
            "is_doubtful": false,
        }),
        json!({
            "student_answer_id": answer_id_for(7),
            "answer_payload": json!({ "option_id": q_pairs[7].1[0].id }).to_string(),
            "is_doubtful": false,
        }),
        json!({
            "student_answer_id": answer_id_for(8),
            "answer_payload": json!({ "option_id": q_pairs[8].1[0].id, "argument": "Meningkatkan pemahaman." }).to_string(),
            "is_doubtful": false,
        }),
    ];

    app.post("/api/exam/answers")
        .with_cookies_from(&login)
        .json(json!({ "items": batch_items }))
        .await
        .assert_ok();

    // Proktor snapshot shows 9/9 answered
    let snap_res = app
        .get(format!("/proktor/schedules/{}/snapshot.json", schedule.id))
        .acting_as(&admin)
        .await;
    snap_res.assert_ok();
    assert_eq!(snap_res.json()["rows"][0]["answered_count"].as_i64(), Some(9));

    // Finish exam -> grades all 7 objective types to exact 100.0
    app.post("/api/exam/finish")
        .with_cookies_from(&login)
        .json(json!({ "schedule_id": schedule.id }))
        .await
        .assert_ok();

    let result = ExamResult::query()
        .filter(ExamResult::student_exam_id.eq(student_exam_id))
        .first()
        .await?
        .expect("exam result created");
    assert_eq!(result.pg_correct, 1);
    assert_eq!(result.listening_correct, 1);
    assert_eq!(result.pg_complex_correct, 1);
    assert_eq!(result.matching_correct, 1);
    assert_eq!(result.short_answer_correct, 1);
    assert_eq!(result.ordering_correct, 1);
    assert_eq!(result.true_false_correct, 1);
    assert_eq!(result.unanswered_count, 0);
    assert!((result.total_score - 100.0).abs() < 0.01);

    // Result page accessible
    app.get(format!("/exam/schedules/{}/result", schedule.id))
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Exam/Result")
        .has("results");

    Ok(())
}

#[laravel::test]
async fn anti_cheat_suspends_normal_student_respects_antiblock_and_proctor_interventions(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let subject = Subject::factory().create().await?;
    let (bank, _) = seed_multi_type_bank(&admin, &subject).await?;

    let normal_stu = Student::factory().create().await?;
    let mut vip_stu = Student::factory().create().await?;
    update!(vip_stu { antiblock: true }).await?;

    let mut schedule = create!(ExamSchedule::factory() {
        alias: "UJIAN-ANTICHEAT",
        status: ExamScheduleStatus::Active,
        active_session: 1,
        require_token: false,
        max_tab_leaves: 2,
        min_test_minutes: 30,
    })
    .await?;
    schedule.question_banks().sync(&[bank.id]).await?;

    let normal_login = app
        .post("/exam/login")
        .form([
            ("exam_number", normal_stu.exam_number.as_str()),
            ("password", "123456"),
        ])
        .await;
    let start_normal = app
        .post(format!("/api/exam/schedules/{}/start", schedule.id))
        .with_cookies_from(&normal_login)
        .json(json!({}))
        .await;
    start_normal.assert_ok();
    let normal_se_id: laravel::str::Uuid = start_normal.json()["student_exam_id"]
        .as_str()
        .expect("se id")
        .parse()
        .expect("uuid");

    // min_test_minutes = 30 blocks early student finish
    app.post("/api/exam/finish")
        .with_cookies_from(&normal_login)
        .json(json!({ "schedule_id": schedule.id }))
        .await
        .assert_invalid(&["schedule_id"]);

    // 1st tab leave -> warning only
    let l1 = app
        .post("/api/exam/leave-counter")
        .with_cookies_from(&normal_login)
        .json(json!({ "schedule_id": schedule.id }))
        .await;
    l1.assert_ok();
    assert_eq!(l1.json()["blocked"].as_bool(), Some(false));

    // 2nd tab leave (>= max_tab_leaves=2) -> auto-suspend & clear session token
    let l2 = app
        .post("/api/exam/leave-counter")
        .with_cookies_from(&normal_login)
        .json(json!({ "schedule_id": schedule.id }))
        .await;
    l2.assert_ok();
    assert_eq!(l2.json()["blocked"].as_bool(), Some(true));

    let reloaded_normal = Student::find_or_fail(normal_stu.id).await?;
    assert_eq!(reloaded_normal.status, StudentStatus::Suspended);
    assert!(reloaded_normal.session_token_hash.is_none());

    // VIP antiblock student survives >2 tab leaves without suspension
    let vip_login = app
        .post("/exam/login")
        .form([
            ("exam_number", vip_stu.exam_number.as_str()),
            ("password", "123456"),
        ])
        .await;
    app.post(format!("/api/exam/schedules/{}/start", schedule.id))
        .with_cookies_from(&vip_login)
        .json(json!({}))
        .await
        .assert_ok();

    for _ in 0..3 {
        let res = app
            .post("/api/exam/leave-counter")
            .with_cookies_from(&vip_login)
            .json(json!({ "schedule_id": schedule.id }))
            .await;
        res.assert_ok();
        assert_eq!(res.json()["blocked"].as_bool(), Some(false));
    }

    // Proktor interventions: +extra_time, bulk-unblock, force-finish, reset
    app.post("/proktor/students/bulk-unblock")
        .acting_as(&admin)
        .json(json!({ "student_ids": [normal_stu.id] }))
        .await
        .assert_redirect();
    assert_eq!(Student::find_or_fail(normal_stu.id).await?.status, StudentStatus::Active);

    app.post(format!("/proktor/student-exams/{}/extra-time", normal_se_id))
        .acting_as(&admin)
        .json(json!({ "minutes": 10 }))
        .await
        .assert_redirect();
    assert_eq!(StudentExam::find_or_fail(normal_se_id).await?.extra_minutes, 10);

    // Lower min_test_minutes just for completeness then force-finish via Proktor
    update!(schedule { min_test_minutes: 0 }).await?;
    app.post(format!("/proktor/student-exams/{}/force-finish", normal_se_id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert_eq!(
        StudentExam::find_or_fail(normal_se_id).await?.status,
        StudentExamStatus::Finished
    );

    // Reset exam soft-deletes attempt & allows re-test
    app.post(format!("/proktor/student-exams/{}/reset", normal_se_id))
        .acting_as(&admin)
        .await
        .assert_redirect();
    assert!(StudentExam::find_or_fail(normal_se_id).await?.deleted_at.is_some());

    app.assert_database_has(
        "audit_logs",
        json!({ "action": "student_exam.reset" }),
    )
    .await;

    Ok(())
}
