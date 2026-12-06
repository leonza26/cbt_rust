use app::models::{MediaDirectory, MediaFile, User};
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
async fn uploading_image_converts_to_webp_and_rejects_invalid_formats(
    app: Application,
) -> laravel::Result<()> {
    let disk = storage::fake("media")?;
    let admin = User::factory().admin().create().await?;
    let dir = MediaDirectory::factory().create().await?;

    app.post("/media/files")
        .acting_as(&admin)
        .attach("file", Attachment::fake_image("diagram.png", 64, 64))
        .form([("directory_id", dir.id.to_string().as_str())])
        .await
        .assert_redirect();

    let stored = MediaFile::query()
        .filter(MediaFile::directory_id.eq(dir.id))
        .filter(MediaFile::deleted_at.is_null())
        .first()
        .await?
        .expect("media file record created");

    assert_eq!(stored.extension, "webp");
    assert_eq!(stored.mime_type, "image/webp");
    disk.assert_exists(&stored.relative_path).await;

    // Unsupported extension must be rejected cleanly
    app.post("/media/files")
        .acting_as(&admin)
        .attach("file", Attachment::from_data(b"plain text".to_vec(), "notes.txt"))
        .form([("directory_id", dir.id.to_string().as_str())])
        .await
        .assert_invalid(&["file"]);

    Ok(())
}

#[laravel::test]
async fn guru_cannot_delete_another_teachers_private_directory(
    app: Application,
) -> laravel::Result<()> {
    let guru_a = User::factory().guru().create().await?;
    let guru_b = User::factory().guru().create().await?;

    let private_dir = create!(MediaDirectory {
        name: "Privat Guru A",
        slug: "privat-guru-a",
        created_by: Some(guru_a.id),
    })
    .await?;

    app.delete(format!("/media/directories/{}", private_dir.id))
        .acting_as(&guru_b)
        .await
        .assert_forbidden();

    Ok(())
}
