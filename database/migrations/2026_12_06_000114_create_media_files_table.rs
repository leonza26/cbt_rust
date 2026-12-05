use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("media_files", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.uuid("id").primary();
            table.foreign_uuid("directory_id").references("media_directories").cascade_on_delete().name("media_files_dir_fk");
            table.string("filename");
            table.string("relative_path").length(500);
            table.string("mime_type").length(100);
            table.string("extension").length(20);
            table.big_integer("size_bytes").default(0);
            table.uuid("deleted_by").nullable();
            table.soft_deletes();
            table.timestamps();

            table.index(["directory_id", "filename"]).name("media_files_dir_filename_idx");
        })
        .await
}
