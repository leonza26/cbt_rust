use laravel::db::AnyTransaction;

pub async fn migrate(tx: &mut AnyTransaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("school_profiles", |table| {
            table.engine("InnoDB");
            table.charset("utf8mb4");
            table.collation("utf8mb4_unicode_ci");

            table.uuid("id").primary();
            table.string("school_name");
            table.string("education_level").length(50).default("MA");
            table.string("npsn_nsm").length(50).nullable();
            table.text("address").nullable();
            table.string("phone").length(50).nullable();
            table.string("email").length(120).nullable();
            table.string("headmaster_name").nullable();
            table.string("headmaster_nip").length(50).nullable();
            table.string("logo_path").length(500).nullable();
            table.string("letterhead_line_1").nullable();
            table.string("letterhead_line_2").nullable();
            table.string("active_academic_year").length(30).default("2026/2027");
            table.boolean("is_active").default(true);
            table.timestamps();
        })
        .await
}
