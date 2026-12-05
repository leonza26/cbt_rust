use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subject_correctors", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.foreign_uuid("subject_id").references("subjects").cascade_on_delete().name("subj_corr_subject_fk");
            table.foreign_uuid("user_id").references("users").cascade_on_delete().name("subj_corr_user_fk");

            table.primary(["subject_id", "user_id"]);
        })
        .await
}
