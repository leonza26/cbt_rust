use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("subject_departments", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.foreign_uuid("subject_id").references("subjects").cascade_on_delete().name("subj_depts_subject_fk");
            table.foreign_uuid("department_id").references("departments").cascade_on_delete().name("subj_depts_dept_fk");

            table.primary(["subject_id", "department_id"]);
        })
        .await
}
