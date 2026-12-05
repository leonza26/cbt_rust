use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subjects", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.uuid("id").primary();
            table.string("code").length(50);
            table.string("name");
            table.boolean("all_departments").default(true);
            table.foreign_uuid("religion_id").nullable().references("religions").null_on_delete().name("subjects_religion_fk");
            table.uuid("deleted_by").nullable();
            table.soft_deletes();
            table.timestamps();

            table.index("code");
        })
        .await
}
