use std::io::{Cursor, Write};

use app::models::{
    BankWeights, MediaDirectory, Question, QuestionBank, QuestionOption, Subject, User,
    question_layout, question_type,
};
use image::{DynamicImage, ImageFormat};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use zip::ZipWriter;
use zip::write::SimpleFileOptions;

fn build_sample_docx_with_image() -> Vec<u8> {
    let img = DynamicImage::new_rgb8(16, 16);
    let mut png_bytes = Vec::new();
    img.write_to(&mut Cursor::new(&mut png_bytes), ImageFormat::Png)
        .expect("encode png");

    let rels_xml = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/image" Target="media/image1.png"/>
</Relationships>"#;

    let doc_xml = br#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"
            xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main"
            xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships">
  <w:body>
    <w:p><w:r><w:t>S:1) Perhatikan gambar berikut:</w:t></w:r></w:p>
    <w:p><w:r><w:drawing><a:blip r:embed="rId1"/></w:drawing></w:r></w:p>
    <w:p><w:r><w:t>A:) Pilihan Pertama</w:t></w:r></w:p>
    <w:p><w:r><w:t>B:) Pilihan Kedua</w:t></w:r></w:p>
    <w:p><w:r><w:t>JAWAB: B</w:t></w:r></w:p>
  </w:body>
</w:document>"#;

    let mut zip_buf = Vec::new();
    {
        let mut zip = ZipWriter::new(Cursor::new(&mut zip_buf));
        let opts = SimpleFileOptions::default();
        zip.start_file("word/_rels/document.xml.rels", opts)
            .expect("start rels");
        zip.write_all(rels_xml).expect("write rels");
        zip.start_file("word/document.xml", opts)
            .expect("start doc");
        zip.write_all(doc_xml).expect("write doc");
        zip.start_file("word/media/image1.png", opts)
            .expect("start img");
        zip.write_all(&png_bytes).expect("write img");
        zip.finish().expect("finish docx zip");
    }
    zip_buf
}

#[laravel::test]
async fn question_bank_crud_weights_ownership_lock_and_duplicate_work(
    app: Application,
) -> laravel::Result<()> {
    let guru_a = User::factory().guru().create().await?;
    let guru_b = User::factory().guru().create().await?;
    let subject = Subject::factory().create().await?;

    // Invalid weights sum (80 != 100) rejected
    app.post("/question-banks")
        .acting_as(&guru_a)
        .json(json!({
            "code": "BANK-ERR-01",
            "subject_id": subject.id,
            "quota_pg": 10,
            "option_count_pg": 4,
            "option_count_listening": 4,
            "weights": { "pilihan_ganda": 80 },
        }))
        .await
        .assert_invalid(&["weights"]);

    // Valid creation auto-creates directory
    app.post("/question-banks")
        .acting_as(&guru_a)
        .json(json!({
            "code": "BANK-ARB-01",
            "subject_id": subject.id,
            "quota_pg": 10,
            "option_count_pg": 4,
            "option_count_listening": 4,
            "weights": { "pilihan_ganda": 100 },
        }))
        .await
        .assert_redirect();

    let bank = QuestionBank::query()
        .filter(QuestionBank::code.eq("BANK-ARB-01"))
        .first()
        .await?
        .expect("bank created");

    // Guru B cannot edit Guru A's bank
    app.get(format!("/question-banks/{}/questions", bank.id))
        .acting_as(&guru_b)
        .await
        .assert_forbidden();

    // Guru A creates a PG question with XSS payload stripped
    app.post(format!("/question-banks/{}/questions", bank.id))
        .acting_as(&guru_a)
        .json(json!({
            "question_type": question_type::PG,
            "layout": question_layout::STANDARD,
            "prompt_html": "<p>Apa ibu kota Riau?</p><script>alert(1)</script>",
            "is_rtl": false,
            "max_audio_plays": 0,
            "options": [
                { "option_html": "Pekanbaru", "is_correct": true },
                { "option_html": "Dumai", "is_correct": false },
            ],
        }))
        .await
        .assert_redirect();

    let saved_q = Question::query()
        .filter(Question::question_bank_id.eq(bank.id))
        .first()
        .await?
        .expect("question created");
    assert!(!saved_q.prompt_html.contains("<script"));

    // Lock bank -> blocks adding more questions until unlocked
    app.post(format!("/question-banks/{}/toggle-lock", bank.id))
        .acting_as(&guru_a)
        .json(json!({}))
        .await
        .assert_redirect();

    app.post(format!("/question-banks/{}/questions", bank.id))
        .acting_as(&guru_a)
        .json(json!({
            "question_type": question_type::ESSAY,
            "layout": question_layout::STANDARD,
            "prompt_html": "<p>Soal saat terkunci</p>",
            "max_audio_plays": 0,
            "options": [],
        }))
        .await
        .assert_forbidden();

    // Unlock and duplicate bank
    app.post(format!("/question-banks/{}/toggle-lock", bank.id))
        .acting_as(&guru_a)
        .json(json!({}))
        .await
        .assert_redirect();

    app.post(format!("/question-banks/{}/duplicate", bank.id))
        .acting_as(&guru_a)
        .await
        .assert_redirect();

    let banks_after = QuestionBank::query()
        .filter(QuestionBank::deleted_at.is_null())
        .get()
        .await?;
    assert_eq!(banks_after.len(), 2);

    let cloned_bank = banks_after
        .into_iter()
        .find(|b| b.id != bank.id)
        .expect("cloned bank exists");
    let cloned_questions = Question::query()
        .filter(Question::question_bank_id.eq(cloned_bank.id))
        .get()
        .await?;
    assert_eq!(cloned_questions.len(), 1);

    let cloned_options = QuestionOption::query()
        .filter(QuestionOption::question_id.eq(cloned_questions[0].id))
        .get()
        .await?;
    assert_eq!(cloned_options.len(), 2);

    Ok(())
}

#[laravel::test]
async fn supports_multi_type_questions_and_docx_import_preview_before_commit(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let admin = User::factory().admin().create().await?;
    let subject = Subject::factory().create().await?;
    let dir = MediaDirectory::factory().create().await?;

    let bank = create!(QuestionBank {
        code: "BANK-MULTI-9",
        subject_id: subject.id,
        author_id: admin.id,
        directory_id: dir.id,
        weights_json: BankWeights::default().to_value(),
    })
    .await?;

    // Listening + Matching + Short Answer + Agree/Disagree
    app.post(format!("/question-banks/{}/questions", bank.id))
        .acting_as(&admin)
        .json(json!({
            "question_type": question_type::LISTENING,
            "layout": question_layout::STANDARD,
            "prompt_html": "<p>Simak audio berikut.</p>",
            "audio_path": "/media/demo/track1.mp3",
            "max_audio_plays": 2,
            "options": [
                { "option_html": "Benar", "is_correct": true },
                { "option_html": "Salah", "is_correct": false },
            ],
        }))
        .await
        .assert_redirect();

    app.post(format!("/question-banks/{}/questions", bank.id))
        .acting_as(&admin)
        .json(json!({
            "question_type": question_type::MATCHING,
            "layout": question_layout::LEFT_RIGHT,
            "prompt_html": "<p>Pasangkan mufrodat berikut:</p>",
            "max_audio_plays": 0,
            "options": [
                { "option_html": "قلم", "pair_text": "Pena", "is_correct": true },
                { "option_html": "كتاب", "pair_text": "Buku", "is_correct": true },
            ],
        }))
        .await
        .assert_redirect();

    let count_before_import = Question::query()
        .filter(Question::question_bank_id.eq(bank.id))
        .get()
        .await?
        .len();
    assert_eq!(count_before_import, 2);

    // Import Preview from .docx ZIP (must extract image to WebP without writing Question rows yet)
    let docx_bytes = build_sample_docx_with_image();
    let preview_res = app
        .post(format!("/question-banks/{}/import-preview", bank.id))
        .acting_as(&admin)
        .attach("file", Attachment::from_data(docx_bytes, "naskah.docx"))
        .form([("mode", "docx")])
        .await;

    preview_res.assert_ok();
    let preview_json = preview_res.json();
    assert_eq!(preview_json["extracted_media_count"].as_u64(), Some(1));
    let items = preview_json["items"].as_array().expect("preview items array");
    assert_eq!(items.len(), 1);
    let prompt_preview = items[0]["prompt_html"].as_str().expect("prompt_html");
    assert!(prompt_preview.contains("/media/"));
    assert!(prompt_preview.contains(".webp"));

    // Extract stored image key from `/media/...` and assert fake disk contains the WebP file
    let media_rel = prompt_preview
        .split("/media/")
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("webp relative path in preview html");
    disk.assert_exists(media_rel).await;

    // Preview MUST NOT create questions in DB
    let count_after_preview = Question::query()
        .filter(Question::question_bank_id.eq(bank.id))
        .get()
        .await?
        .len();
    assert_eq!(count_after_preview, 2);

    // Import Commit persists parsed questions into DB and records AuditLog
    app.post(format!("/question-banks/{}/import-commit", bank.id))
        .acting_as(&admin)
        .json(json!({ "items": items }))
        .await
        .assert_redirect();

    let count_after_commit = Question::query()
        .filter(Question::question_bank_id.eq(bank.id))
        .get()
        .await?
        .len();
    assert_eq!(count_after_commit, 3);

    app.assert_database_has(
        "audit_logs",
        json!({
            "actor_id": admin.id.to_string(),
            "action": "question.import",
        }),
    )
    .await;

    Ok(())
}
