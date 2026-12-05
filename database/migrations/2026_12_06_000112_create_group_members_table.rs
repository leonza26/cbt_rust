use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("group_members", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.uuid("id").primary();
            table.foreign_uuid("group_id").references("groups").cascade_on_delete().name("group_members_group_fk");
            table.foreign_uuid("student_id").references("students").cascade_on_delete().name("group_members_student_fk");
            table.uuid("deleted_by").nullable();
            table.soft_deletes();
            table.timestamps();

            table.unique(["group_id", "student_id"]).name("group_members_group_student_uq");
        })
        .await
}
