use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("departments", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.uuid("id").primary();
            table.string("code").length(50).unique();
            table.string("name");
            table.uuid("deleted_by").nullable();
            table.soft_deletes();
            table.timestamps();
        })
        .await
}
