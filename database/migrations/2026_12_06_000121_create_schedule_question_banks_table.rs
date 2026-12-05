use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("schedule_question_banks", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.foreign_uuid("schedule_id").references("exam_schedules").cascade_on_delete().name("sched_qbanks_sched_fk");
            table.foreign_uuid("question_bank_id").references("question_banks").cascade_on_delete().name("sched_qbanks_bank_fk");

            table.primary(["schedule_id", "question_bank_id"]);
        })
        .await
}
