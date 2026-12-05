use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("schedule_session_students", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.foreign_uuid("schedule_id").references("exam_schedules").cascade_on_delete().name("sched_sess_sched_fk");
            table.tiny_integer("session_number");
            table.foreign_uuid("student_id").references("students").cascade_on_delete().name("sched_sess_student_fk");

            table.primary(["schedule_id", "session_number", "student_id"]);
        })
        .await
}
