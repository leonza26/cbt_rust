use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("exam_tokens", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.uuid("id").primary();
            table.string("token").length(12);
            table.boolean("is_released").default(false);
            table.timestamp("expires_at").nullable();
            table.foreign_uuid("released_by").nullable().references("users").null_on_delete().name("exam_tokens_user_fk");
            table.timestamps();

            table.index(["is_released", "expires_at"]).name("exam_tokens_released_exp_idx");
        })
        .await
}
