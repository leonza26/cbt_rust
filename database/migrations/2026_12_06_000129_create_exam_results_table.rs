use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("exam_results", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.uuid("id").primary();
            table.foreign_uuid("student_exam_id").references("student_exams").cascade_on_delete().name("exam_results_se_fk");
            table.foreign_uuid("question_bank_id").references("question_banks").cascade_on_delete().name("exam_results_qbank_fk");
            table.foreign_uuid("student_id").references("students").cascade_on_delete().name("exam_results_stu_fk");
            table.foreign_uuid("schedule_id").references("exam_schedules").cascade_on_delete().name("exam_results_sched_fk");
            table.integer("pg_correct").default(0);
            table.integer("pg_wrong").default(0);
            table.integer("pg_complex_correct").default(0);
            table.integer("pg_complex_wrong").default(0);
            table.integer("listening_correct").default(0);
            table.integer("listening_wrong").default(0);
            table.integer("short_answer_correct").default(0);
            table.integer("short_answer_wrong").default(0);
            table.integer("matching_correct").default(0);
            table.integer("matching_wrong").default(0);
            table.integer("ordering_correct").default(0);
            table.integer("ordering_wrong").default(0);
            table.integer("true_false_correct").default(0);
            table.integer("true_false_wrong").default(0);
            table.double("essay_score").default(0.0);
            table.double("argument_score").default(0.0);
            table.integer("unanswered_count").default(0);
            table.double("total_score").default(0.0);
            table.uuid("deleted_by").nullable();
            table.soft_deletes();
            table.timestamps();

            table.unique(["student_id", "schedule_id", "question_bank_id"]).name("exam_results_stu_sched_bank_uq");
        })
        .await
}
