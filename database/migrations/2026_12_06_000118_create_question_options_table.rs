use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("question_options", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.uuid("id").primary();
            table.foreign_uuid("question_id").references("questions").cascade_on_delete().name("qoptions_question_fk");
            table.integer("sort_order").default(0);
            table.long_text("option_html");
            table.boolean("is_correct").default(false);
            table.json("meta_json").nullable();
            table.uuid("deleted_by").nullable();
            table.soft_deletes();
            table.timestamps();

            table.index(["question_id", "is_correct"]).name("qoptions_question_correct_idx");
        })
        .await
}
