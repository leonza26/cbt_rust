use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("students", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.uuid("id").primary();
            table.string("exam_number").length(50).unique();
            table.string("name");
            table.integer("session_number").default(1);
            table.foreign_uuid("religion_id").references("religions").restrict_on_delete().name("students_religion_fk");
            table.foreign_uuid("department_id").references("departments").restrict_on_delete().name("students_dept_fk");
            table.string("password_hash");
            table.text("card_password_encrypted").nullable();
            table.string("session_token_hash").length(64).nullable();
            table.enumeration("status", ["active", "suspended"]).default("active");
            table.string("block_reason").nullable();
            table.boolean("antiblock").default(false);
            table.uuid("deleted_by").nullable();
            table.soft_deletes();
            table.timestamps();

            table.index("session_token_hash").name("students_session_token_idx");
            table.index(["session_number", "status"]).name("students_session_status_idx");
        })
        .await
}
