use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("essay_grades", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.uuid("id").primary();
            table.foreign_uuid("question_bank_id").references("question_banks").cascade_on_delete().name("essay_grades_qbank_fk");
            table.foreign_uuid("student_id").references("students").cascade_on_delete().name("essay_grades_student_fk");
            table.foreign_uuid("student_answer_id").unique().references("student_answers").cascade_on_delete().name("essay_grades_answer_fk");
            table.foreign_uuid("corrected_by").references("users").cascade_on_delete().name("essay_grades_user_fk");
            table.double("point");
            table.uuid("deleted_by").nullable();
            table.soft_deletes();
            table.timestamps();
        })
        .await
}
