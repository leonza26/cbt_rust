use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("exam_schedules", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.uuid("id").primary();
            table.string("alias").length(100);
            table.foreign_uuid("event_id").nullable().references("exam_events").null_on_delete().name("schedules_event_fk");
            table.date("exam_date");
            table.time("start_time");
            table.integer("duration_seconds");
            table.integer("min_test_minutes").default(0);
            table.enumeration("status", ["inactive", "active", "finished"]).default("inactive");
            table.tiny_integer("active_session").default(1);
            table.boolean("view_result").default(false);
            table.boolean("shuffle_questions").default(true);
            table.boolean("shuffle_options").default(true);
            table.boolean("require_token").default(true);
            table.tiny_integer("max_tab_leaves").default(3);
            table.boolean("seb_required").default(false);
            table.string("seb_browser_key").nullable();
            table.json("question_type_order").nullable();
            table.json("session_started_at").nullable();
            table.uuid("deleted_by").nullable();
            table.soft_deletes();
            table.timestamps();

            table.index(["exam_date", "status", "event_id"]).name("schedules_date_status_event_idx");
        })
        .await
}
