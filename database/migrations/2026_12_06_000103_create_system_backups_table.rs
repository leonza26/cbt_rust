use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("system_backups", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.id();
            table.string("filename");
            table.string("app_version").length(40);
            table.enumeration("backup_type", ["BACKUP", "RESTORE"]);
            table.enumeration("status", ["SUCCESS", "FAILED"]);
            table.json("detail").nullable();
            table.foreign_uuid("created_by").nullable().references("users").null_on_delete().name("sys_backups_user_fk");
            table.timestamp("created_at").use_current();
        })
        .await
}
