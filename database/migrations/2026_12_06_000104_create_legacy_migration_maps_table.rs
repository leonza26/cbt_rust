use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("legacy_migration_maps", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.id();
            table.string("entity_type").length(60);
            table.string("legacy_id").length(64);
            table.string("new_id").length(64);
            table.string("checksum").length(64).nullable();
            table.timestamp("migrated_at").use_current();

            table.unique(["entity_type", "legacy_id"]).name("legacy_maps_entity_id_uq");
        })
        .await
}
