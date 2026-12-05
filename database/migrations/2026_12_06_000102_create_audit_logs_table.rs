use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("audit_logs", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.id();
            table.uuid("actor_id").nullable();
            table.string("actor_role").length(20);
            table.string("action").length(100);
            table.string("target_type").length(60);
            table.string("target_id").length(36).nullable();
            table.json("metadata").nullable();
            table.string("ip_address").length(45).nullable();
            table.timestamp("created_at").use_current();

            table.index(["action", "created_at"]).name("audit_logs_action_created_idx");
            table.index(["target_type", "target_id"]).name("audit_logs_target_idx");
        })
        .await
}
