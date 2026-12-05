use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("questions", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.uuid("id").primary();
            table.foreign_uuid("question_bank_id").references("question_banks").cascade_on_delete().name("questions_bank_fk");
            table.tiny_integer("question_type");
            table.tiny_integer("layout").default(1);
            table.boolean("case_sensitive").default(true);
            table.boolean("is_rtl").default(false);
            table.long_text("prompt_html");
            table.long_text("reference_html").nullable();
            table.string("audio_path").length(500).nullable();
            table.tiny_integer("max_audio_plays").default(0);
            table.text("direction").nullable();
            table.long_text("analysis_json").nullable();
            table.uuid("deleted_by").nullable();
            table.soft_deletes();
            table.timestamps();

            table.index(["question_bank_id", "question_type"]).name("questions_bank_type_idx");
        })
        .await
}
