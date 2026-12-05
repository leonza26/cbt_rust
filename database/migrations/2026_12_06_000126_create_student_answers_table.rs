use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("student_answers", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.uuid("id").primary();
            table.foreign_uuid("student_exam_id").references("student_exams").cascade_on_delete().name("sa_student_exam_fk");
            table.foreign_uuid("question_bank_id").references("question_banks").cascade_on_delete().name("sa_qbank_fk");
            table.foreign_uuid("question_id").references("questions").cascade_on_delete().name("sa_question_fk");
            table.foreign_uuid("student_id").references("students").cascade_on_delete().name("sa_student_fk");
            table.foreign_uuid("schedule_id").references("exam_schedules").cascade_on_delete().name("sa_schedule_fk");
            table.integer("display_order").default(0);
            table.json("option_order_json").nullable();
            table.long_text("answer_payload").nullable();
            table.boolean("is_doubtful").default(false);
            table.boolean("is_correct").default(false);
            table.boolean("is_answered").default(false);
            table.integer("audio_play_count").default(0);
            table.uuid("deleted_by").nullable();
            table.soft_deletes();
            table.timestamps();

            table.index(["student_exam_id", "display_order"]).name("sa_exam_order_idx");
            table.index(["question_bank_id", "question_id", "student_id", "schedule_id"]).name("sa_bank_q_student_sched_idx");
        })
        .await
}
