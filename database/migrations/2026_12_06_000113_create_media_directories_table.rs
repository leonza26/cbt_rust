use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("media_directories", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.uuid("id").primary();
            table.string("name");
            table.string("slug").length(120).unique();
            table.foreign_uuid("created_by").nullable().references("users").null_on_delete().name("media_dirs_user_fk");
            table.uuid("deleted_by").nullable();
            table.soft_deletes();
            table.timestamps();
        })
        .await
}
