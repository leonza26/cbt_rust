use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("adaptive_question_banks", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.uuid("id").primary();
            table.foreign_uuid("subject_id").references("subjects").cascade_on_delete().name("adaptive_qbanks_subj_fk");
            table.string("code").length(100);
            table.string("name");
            table.integer("max_pg").default(40);
            table.uuid("deleted_by").nullable();
            table.soft_deletes();
            table.timestamps();

            table.index(["subject_id", "code"]).name("adaptive_qbanks_subj_code_idx");
        })
        .await
}
