use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("schedule_groups", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.foreign_uuid("schedule_id").references("exam_schedules").cascade_on_delete().name("sched_groups_sched_fk");
            table.foreign_uuid("group_id").references("groups").cascade_on_delete().name("sched_groups_group_fk");

            table.primary(["schedule_id", "group_id"]);
        })
        .await
}
