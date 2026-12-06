use std::sync::{Arc, Mutex};

use app::models::{
    ArgumentGrade, BankWeights, EssayGrade, ExamEvent, ExamResult, ExamSchedule,
    ExamScheduleStatus, MediaDirectory, Question, QuestionBank, QuestionOption, Student,
    StudentAnswer, StudentExam, StudentExamStatus, Subject, User, question_layout, question_type,
};
use laravel::db;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::testing::prelude::*;
use rust_xlsxwriter::Workbook;

fn extract_path_and_query(full_url: &str) -> String {
    if let Some(pos) = full_url.find("/downloads/") {
        full_url[pos..].to_owned()
    } else {
        full_url.to_owned()
    }
}

#[laravel::test]
async fn online_essay_and_argument_grading_recalculates_total_score_and_enforces_corrector_scope(
    app: Application,
) -> laravel::Result<()> {
    let author = User::factory().guru().create().await?;
    let corrector_guru = User::factory().guru().create().await?;
    let other_guru = User::factory().guru().create().await?;
    let subject = Subject::factory().create().await?;

    // Beri hak korektor pada `corrector_guru` melalui `subject_correctors`
    let subj_id = subject.id;
    let corr_id = corrector_guru.id;
    db::query!("INSERT INTO subject_correctors (subject_id, user_id) VALUES ({subj_id}, {corr_id})")
        .insert()
        .await?;

    let dir = MediaDirectory::factory().create().await?;
    let bank = create!(QuestionBank {
        code: "BANK-SUBJ-01",
        subject_id: subject.id,
        author_id: author.id,
        directory_id: dir.id,
        quota_pg: 1,
        quota_essay: 1,
        quota_agree_disagree: 1,
        weights_json: BankWeights {
            pilihan_ganda: 40,
            esay: 35,
            setuju_tidak: 25,
            ..Default::default()
        }
        .to_value(),
    })
    .await?;

    let q_pg = create!(Question {
        question_bank_id: bank.id,
        question_type: question_type::PG,
        layout: question_layout::STANDARD,
        prompt_html: "<p>PG 1?</p>",
    })
    .await?;
    let opt_pg = create!(QuestionOption {
        question_id: q_pg.id,
        sort_order: 0,
        option_html: "Benar",
        is_correct: true,
    })
    .await?;

    let q_essay = create!(Question {
        question_bank_id: bank.id,
        question_type: question_type::ESSAY,
        layout: question_layout::STANDARD,
        prompt_html: "<p>Jelaskan hikmah puasa.</p>",
        reference_html: Some("<p>Melatih ketakwaan dan kesabaran.</p>".to_owned()),
    })
    .await?;

    let q_arg = create!(Question {
        question_bank_id: bank.id,
        question_type: question_type::AGREE_DISAGREE,
        layout: question_layout::STANDARD,
        prompt_html: "<p>Apakah ujian daring melatih kejujuran?</p>",
    })
    .await?;
    let opt_arg = create!(QuestionOption {
        question_id: q_arg.id,
        sort_order: 0,
        option_html: "Setuju",
        is_correct: true,
    })
    .await?;

    let student = Student::factory().create().await?;
    let schedule = create!(ExamSchedule {
        alias: "PAS-SUBJ-01",
        exam_date: laravel::time::today(),
        start_time: laravel::time::civil::Time::constant(7, 30, 0, 0),
        duration_seconds: 3600,
        status: ExamScheduleStatus::Active,
        active_session: 1,
    })
    .await?;

    let se = create!(StudentExam {
        student_id: student.id,
        schedule_id: schedule.id,
        status: StudentExamStatus::Finished,
        remaining_seconds: 0,
    })
    .await?;

    let _ans_pg = create!(StudentAnswer {
        student_exam_id: se.id,
        question_bank_id: bank.id,
        question_id: q_pg.id,
        student_id: student.id,
        schedule_id: schedule.id,
        display_order: 0,
        answer_payload: Some(serde_json::json!({ "option_id": opt_pg.id }).to_string()),
        is_correct: true,
        is_answered: true,
    })
    .await?;

    let ans_essay = create!(StudentAnswer {
        student_exam_id: se.id,
        question_bank_id: bank.id,
        question_id: q_essay.id,
        student_id: student.id,
        schedule_id: schedule.id,
        display_order: 1,
        answer_payload: Some(serde_json::json!({ "text": "Puasa melatih ketakwaan." }).to_string()),
        is_correct: false,
        is_answered: true,
    })
    .await?;

    let ans_arg = create!(StudentAnswer {
        student_exam_id: se.id,
        question_bank_id: bank.id,
        question_id: q_arg.id,
        student_id: student.id,
        schedule_id: schedule.id,
        display_order: 2,
        answer_payload: Some(
            serde_json::json!({
                "option_id": opt_arg.id,
                "argument": "Karena peserta diawasi nurani dan sistem."
            })
            .to_string(),
        ),
        is_correct: true,
        is_answered: true,
    })
    .await?;

    // Guru tanpa hak korektor wajib ditolak 403
    app.get(format!("/grading/banks/{}", bank.id))
        .acting_as(&other_guru)
        .await
        .assert_forbidden();

    app.post(format!("/grading/answers/{}", ans_essay.id))
        .acting_as(&other_guru)
        .json(json!({ "point": 25.0 }))
        .await
        .assert_forbidden();

    // Corrector guru membuka hub koreksi & menilai Esai + Argumen
    app.get("/grading")
        .acting_as(&corrector_guru)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Grading/Index")
        .has("banks");

    app.get(format!("/grading/banks/{}", bank.id))
        .acting_as(&corrector_guru)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Grading/BankGrading")
        .has_count("items", 2);

    // Nilai Esai = 30.0 (bobot PG 40 + Esai 30 = 70)
    app.post(format!("/grading/answers/{}", ans_essay.id))
        .acting_as(&corrector_guru)
        .json(json!({ "point": 30.0 }))
        .await
        .assert_redirect();

    // Nilai Argumen = 22.5 (total = 40 + 30 + 22.5 = 92.5)
    app.post(format!("/grading/answers/{}", ans_arg.id))
        .acting_as(&corrector_guru)
        .json(json!({ "point": 22.5 }))
        .await
        .assert_redirect();

    let e_grade = EssayGrade::query()
        .filter(EssayGrade::student_answer_id.eq(ans_essay.id))
        .first()
        .await?
        .expect("essay grade saved");
    assert_eq!(e_grade.point, 30.0);

    let a_grade = ArgumentGrade::query()
        .filter(ArgumentGrade::student_answer_id.eq(ans_arg.id))
        .first()
        .await?
        .expect("argument grade saved");
    assert_eq!(a_grade.point, 22.5);

    let result = ExamResult::query()
        .filter(ExamResult::student_exam_id.eq(se.id))
        .filter(ExamResult::question_bank_id.eq(bank.id))
        .first()
        .await?
        .expect("exam result computed");
    assert_eq!(result.essay_score, 30.0);
    assert_eq!(result.argument_score, 22.5);
    assert_eq!(result.total_score, 92.5);

    app.assert_database_has(
        "audit_logs",
        json!({
            "actor_id": corrector_guru.id.to_string(),
            "action": "grading.score_updated",
            "target_id": ans_arg.id.to_string(),
        }),
    )
    .await;

    Ok(())
}

#[laravel::test]
async fn offline_excel_grading_template_signed_url_and_reimport(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let bank = create!(QuestionBank {
        code: "BANK-OFFLINE-ESAI",
        subject_id: Subject::factory().create().await?.id,
        author_id: admin.id,
        directory_id: MediaDirectory::factory().create().await?.id,
        quota_essay: 1,
        weights_json: BankWeights {
            pilihan_ganda: 0,
            esay: 100,
            ..Default::default()
        }
        .to_value(),
    })
    .await?;

    let q_essay = create!(Question {
        question_bank_id: bank.id,
        question_type: question_type::ESSAY,
        layout: question_layout::STANDARD,
        prompt_html: "<p>Uraikan rukun Islam.</p>",
    })
    .await?;

    let student = Student::factory().create().await?;
    let schedule = ExamSchedule::factory().create().await?;
    let se = create!(StudentExam {
        student_id: student.id,
        schedule_id: schedule.id,
        status: StudentExamStatus::Finished,
    })
    .await?;

    let ans = create!(StudentAnswer {
        student_exam_id: se.id,
        question_bank_id: bank.id,
        question_id: q_essay.id,
        student_id: student.id,
        schedule_id: schedule.id,
        display_order: 0,
        answer_payload: Some(serde_json::json!({ "text": "Syahadat, shalat, zakat, puasa, haji." }).to_string()),
        is_answered: true,
    })
    .await?;

    // Signed URL diambil langsung dari halaman Inertia koreksi bank
    let captured_url = Arc::new(Mutex::new(String::new()));
    let captured_ref = Arc::clone(&captured_url);
    app.get(format!("/grading/banks/{}", bank.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .satisfies("templateDownloadUrl", move |url: String| {
            *captured_ref.lock().expect("lock") = url;
            true
        });

    let signed_path = extract_path_and_query(&captured_url.lock().expect("lock"));
    let download_res = app.get(&signed_path).acting_as(&admin).await;
    download_res
        .assert_ok()
        .assert_download(&format!("template-koreksi-{}.xlsx", bank.code));
    assert!(
        download_res.text().starts_with("PK"),
        "expected XLSX ZIP magic PK header"
    );

    // Tanpa signature / signature dipalsukan -> wajib ditolak 403
    app.get(format!("/downloads/grading/essays/{}/template", bank.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.get(format!("{}tampered", signed_path))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    // Buat file Excel hasil koreksi guru dan import kembali
    let mut wb = Workbook::new();
    let sheet = wb.add_worksheet();
    for (c, h) in [
        "Answer ID",
        "Tipe",
        "No Ujian",
        "Nama Peserta",
        "Pertanyaan",
        "Jawaban Peserta",
        "Nilai Saat Ini",
        "Nilai Baru",
    ]
    .iter()
    .enumerate()
    {
        sheet.write_string(0, c as u16, *h).expect("write header");
    }
    sheet
        .write_string(1, 0, ans.id.to_string())
        .expect("write answer id");
    sheet.write_string(1, 1, "ESAI").expect("write tipe");
    sheet.write_number(1, 7, 88.5).expect("write score");
    let xlsx_bytes = wb.save_to_buffer().expect("xlsx bytes");

    app.post(format!("/grading/banks/{}/import-excel", bank.id))
        .acting_as(&admin)
        .attach(
            "file",
            Attachment::from_data(xlsx_bytes, "nilai-koreksi.xlsx"),
        )
        .await
        .assert_redirect();

    let grade = EssayGrade::query()
        .filter(EssayGrade::student_answer_id.eq(ans.id))
        .first()
        .await?
        .expect("grade imported");
    assert_eq!(grade.point, 88.5);

    let result = ExamResult::query()
        .filter(ExamResult::student_exam_id.eq(se.id))
        .filter(ExamResult::question_bank_id.eq(bank.id))
        .first()
        .await?
        .expect("result recalculated after excel import");
    assert_eq!(result.total_score, 88.5);

    Ok(())
}

#[laravel::test]
async fn item_analysis_difficulty_labels_and_signed_exports_work(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let subject = Subject::factory().create().await?;
    let dir = MediaDirectory::factory().create().await?;
    let bank = create!(QuestionBank {
        code: "BANK-ANALISIS",
        subject_id: subject.id,
        author_id: admin.id,
        directory_id: dir.id,
        quota_pg: 3,
        weights_json: BankWeights::default().to_value(),
    })
    .await?;

    // Q1 -> Mudah (2/2 benar = 100%)
    // Q2 -> Sedang (1/2 benar = 50%)
    // Q3 -> Sukar (0/2 benar = 0%)
    let q1 = create!(Question {
        question_bank_id: bank.id,
        question_type: question_type::PG,
        layout: question_layout::STANDARD,
        prompt_html: "<p>Soal Mudah</p>",
    })
    .await?;
    let q2 = create!(Question {
        question_bank_id: bank.id,
        question_type: question_type::PG,
        layout: question_layout::STANDARD,
        prompt_html: "<p>Soal Sedang</p>",
    })
    .await?;
    let q3 = create!(Question {
        question_bank_id: bank.id,
        question_type: question_type::PG,
        layout: question_layout::STANDARD,
        prompt_html: "<p>Soal Sukar</p>",
    })
    .await?;

    let event = create!(ExamEvent {
        name: "PAS Ganjil Laporan",
    })
    .await?;
    let schedule = create!(ExamSchedule {
        alias: "PAS-LAP-01",
        event_id: Some(event.id),
        exam_date: laravel::time::today(),
        start_time: laravel::time::civil::Time::constant(7, 30, 0, 0),
        duration_seconds: 3600,
        status: ExamScheduleStatus::Finished,
        active_session: 1,
    })
    .await?;

    let sched_id = schedule.id;
    let bank_id = bank.id;
    db::query!(
        "INSERT INTO schedule_question_banks (schedule_id, question_bank_id) VALUES ({sched_id}, {bank_id})"
    )
    .insert()
    .await?;

    let s1 = Student::factory().create().await?;
    let s2 = Student::factory().create().await?;

    let se1 = create!(StudentExam {
        student_id: s1.id,
        schedule_id: schedule.id,
        status: StudentExamStatus::Finished,
    })
    .await?;
    let se2 = create!(StudentExam {
        student_id: s2.id,
        schedule_id: schedule.id,
        status: StudentExamStatus::Finished,
    })
    .await?;

    for (se, q, ok) in [
        (&se1, &q1, true),
        (&se2, &q1, true),
        (&se1, &q2, true),
        (&se2, &q2, false),
        (&se1, &q3, false),
        (&se2, &q3, false),
    ] {
        create!(StudentAnswer {
            student_exam_id: se.id,
            question_bank_id: bank.id,
            question_id: q.id,
            student_id: se.student_id,
            schedule_id: schedule.id,
            display_order: 0,
            is_answered: true,
            is_correct: ok,
        })
        .await?;
    }

    create!(ExamResult {
        student_exam_id: se1.id,
        question_bank_id: bank.id,
        student_id: s1.id,
        schedule_id: schedule.id,
        pg_correct: 2,
        pg_wrong: 1,
        total_score: 66.67,
    })
    .await?;
    create!(ExamResult {
        student_exam_id: se2.id,
        question_bank_id: bank.id,
        student_id: s2.id,
        schedule_id: schedule.id,
        pg_correct: 1,
        pg_wrong: 2,
        total_score: 33.33,
    })
    .await?;

    // Verifikasi Analisis Butir Soal + tingkat kesukaran
    app.get(format!("/reports/question-banks/{}/analysis", bank.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Reports/ItemAnalysis")
        .equals("summary.mudah", 1)
        .equals("summary.sedang", 1)
        .equals("summary.sukar", 1)
        .equals("items.0.difficulty", "Mudah")
        .equals("items.1.difficulty", "Sedang")
        .equals("items.2.difficulty", "Sukar");

    // Ambil seluruh Signed URL dari ScheduleResults & EventLedger dan uji ekspor Excel/PDF
    let sched_urls = Arc::new(Mutex::new((String::new(), String::new(), String::new())));
    let sched_ref = Arc::clone(&sched_urls);
    app.get(format!("/reports/schedules/{}", schedule.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Reports/ScheduleResults")
        .satisfies("exports.results_excel_url", {
            let r = Arc::clone(&sched_ref);
            move |u: String| {
                r.lock().expect("lock").0 = u;
                true
            }
        })
        .satisfies("exports.absensi_pdf_url", {
            let r = Arc::clone(&sched_ref);
            move |u: Option<String>| {
                r.lock().expect("lock").1 = u.unwrap_or_default();
                true
            }
        })
        .satisfies("banks.0.capaian_excel_url", {
            let r = Arc::clone(&sched_ref);
            move |u: String| {
                r.lock().expect("lock").2 = u;
                true
            }
        });

    let (res_xlsx_url, absensi_pdf_url, capaian_xlsx_url) =
        sched_urls.lock().expect("lock").clone();

    let res_xlsx = app
        .get(extract_path_and_query(&res_xlsx_url))
        .acting_as(&admin)
        .await;
    res_xlsx.assert_ok();
    assert!(res_xlsx.text().starts_with("PK"));

    let capaian_xlsx = app
        .get(extract_path_and_query(&capaian_xlsx_url))
        .acting_as(&admin)
        .await;
    capaian_xlsx.assert_ok();
    assert!(capaian_xlsx.text().starts_with("PK"));

    let absensi_pdf = app
        .get(extract_path_and_query(&absensi_pdf_url))
        .acting_as(&admin)
        .await;
    absensi_pdf.assert_ok();
    assert!(absensi_pdf.text().starts_with("%PDF-1.4"));

    let event_urls = Arc::new(Mutex::new((String::new(), String::new())));
    let event_ref = Arc::clone(&event_urls);
    app.get(format!("/reports/events/{}/ledger", event.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_inertia()
        .component("Reports/EventLedger")
        .satisfies("exports.ledger_excel_url", {
            let r = Arc::clone(&event_ref);
            move |u: String| {
                r.lock().expect("lock").0 = u;
                true
            }
        })
        .satisfies("exports.berita_acara_pdf_url", {
            let r = Arc::clone(&event_ref);
            move |u: Option<String>| {
                r.lock().expect("lock").1 = u.unwrap_or_default();
                true
            }
        });

    let (ledger_xlsx_url, ba_pdf_url) = event_urls.lock().expect("lock").clone();

    let ledger_xlsx = app
        .get(extract_path_and_query(&ledger_xlsx_url))
        .acting_as(&admin)
        .await;
    ledger_xlsx.assert_ok();
    assert!(ledger_xlsx.text().starts_with("PK"));

    let ba_pdf = app
        .get(extract_path_and_query(&ba_pdf_url))
        .acting_as(&admin)
        .await;
    ba_pdf.assert_ok();
    assert!(ba_pdf.text().starts_with("%PDF-1.4"));

    // Unsigned report routes MUST return 403
    app.get(format!("/downloads/reports/results/{}/excel", schedule.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.get(format!("/downloads/reports/absensi/{}/pdf", schedule.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    Ok(())
}
