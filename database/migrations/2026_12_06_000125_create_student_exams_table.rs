use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("student_exams", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.uuid("id").primary();
            table.foreign_uuid("student_id").references("students").cascade_on_delete().name("student_exams_stu_fk");
            table.foreign_uuid("schedule_id").references("exam_schedules").cascade_on_delete().name("student_exams_sched_fk");
            table.timestamp("started_at").nullable();
            table.timestamp("finished_at").nullable();
            table.integer("remaining_seconds").default(0);
            table.integer("extra_minutes").default(0);
            table.enumeration("status", ["standby", "progress", "finished"]).default("standby");
            table.integer("tab_leave_count").default(0);
            table.timestamp("last_heartbeat_at").nullable();
            table.string("client_ip").length(45).nullable();
            table.string("client_browser").length(100).nullable();
            table.uuid("deleted_by").nullable();
            table.soft_deletes();
            table.timestamps();

            table.index(["student_id", "schedule_id", "status"]).name("student_exams_stu_sched_stat_idx");
        })
        .await
}
