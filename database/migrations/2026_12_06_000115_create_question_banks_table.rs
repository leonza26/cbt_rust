use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("question_banks", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.uuid("id").primary();
            table.string("code").length(100);
            table.foreign_uuid("subject_id").references("subjects").cascade_on_delete().name("qbanks_subject_fk");
            table.foreign_uuid("author_id").references("users").cascade_on_delete().name("qbanks_author_fk");
            table.foreign_uuid("directory_id").references("media_directories").cascade_on_delete().name("qbanks_dir_fk");
            table.integer("quota_pg").default(0);
            table.tiny_integer("option_count_pg").default(4);
            table.integer("quota_listening").default(0);
            table.tiny_integer("option_count_listening").default(4);
            table.integer("quota_essay").default(0);
            table.integer("quota_pg_complex").default(0);
            table.integer("quota_short_answer").default(0);
            table.integer("quota_matching").default(0);
            table.integer("quota_ordering").default(0);
            table.integer("quota_true_false").default(0);
            table.integer("quota_agree_disagree").default(0);
            table.json("weights_json");
            table.boolean("is_locked").default(false);
            table.string("lock_key").length(100).nullable();
            table.foreign_uuid("locked_by").nullable().references("users").null_on_delete().name("qbanks_locked_by_fk");
            table.uuid("deleted_by").nullable();
            table.soft_deletes();
            table.timestamps();

            table.index(["code", "subject_id", "author_id"]).name("qbanks_code_subj_author_idx");
        })
        .await
}
