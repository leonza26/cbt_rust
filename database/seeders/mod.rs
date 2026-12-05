use laravel::db::seeder;
use laravel::model::{create, row};

use crate::models::{
    Department, EXAM_GLOBAL_KEY, ExamGlobalSettings, Religion, SchoolProfile, Setting, Student,
    StudentStatus, User, UserRole,
};

/// Seed data awal DiniyahCBT secara idempoten.
#[seeder(default, without_events)]
pub async fn database() -> laravel::Result<()> {
    if SchoolProfile::query().first().await?.is_none() {
        create!(SchoolProfile {
            school_name: "MA Diniyah Puteri Pekanbaru",
            education_level: "MA",
            npsn_nsm: Some("131214710002".to_owned()),
            address: Some("Jl. KH. Ahmad Dahlan No. 100, Pekanbaru, Riau".to_owned()),
            phone: Some("(0761) 23456".to_owned()),
            email: Some("info@diniyahcbt.sch.id".to_owned()),
            headmaster_name: Some("Kepala Madrasah Diniyah Puteri".to_owned()),
            letterhead_line_1: Some("YAYASAN PENDIDIKAN ISLAM DINIYAH PUTERI".to_owned()),
            letterhead_line_2: Some("MADRASAH ALIYAH DINIYAH PUTERI PEKANBARU".to_owned()),
            active_academic_year: "2026/2027",
            is_active: true,
        })
        .await?;
    }

    if Setting::first_where(Setting::key.eq(EXAM_GLOBAL_KEY))
        .await?
        .is_none()
    {
        Setting::upsert_exam_global(&ExamGlobalSettings::default()).await?;
    }

    let religions = [
        ("ISL", "Islam"),
        ("KRS", "Kristen Protestan"),
        ("KTL", "Katolik"),
        ("HND", "Hindu"),
        ("BDH", "Buddha"),
        ("KHC", "Khonghucu"),
    ]
    .map(|(code, name)| {
        row!(Religion {
            id: laravel::str::uuid7(),
            code,
            name,
        })
    });
    Religion::upsert(religions, [Religion::code], [Religion::name]).await?;

    let departments = [("IPA", "Ilmu Pengetahuan Alam"), ("IPS", "Ilmu Pengetahuan Sosial")]
        .map(|(code, name)| {
            row!(Department {
                id: laravel::str::uuid7(),
                code,
                name,
            })
        });
    Department::upsert(departments, [Department::code], [Department::name]).await?;

    seed_staff("Administrator Yayasan", "admin@diniyahcbt.sch.id", UserRole::Admin).await?;
    seed_staff("Proktor Ruang 1", "proktor@diniyahcbt.sch.id", UserRole::Proktor).await?;
    seed_staff("Ustadzah Nadia, S.Pd.I", "guru@diniyahcbt.sch.id", UserRole::Guru).await?;

    if Student::first_where(Student::exam_number.eq("2026-XII-001"))
        .await?
        .is_none()
        && let (Some(islam), Some(ipa)) = (
            Religion::first_where(Religion::code.eq("ISL")).await?,
            Department::first_where(Department::code.eq("IPA")).await?,
        )
    {
        create!(Student {
            exam_number: "2026-XII-001",
            name: "Aisyah Humaira",
            session_number: 1,
            religion: &islam,
            department: &ipa,
            password_hash: "123456",
            card_password_encrypted: "123456",
            status: StudentStatus::Active,
            antiblock: false,
        })
        .await?;
    }

    Ok(())
}

async fn seed_staff(name: &str, email: &str, role: UserRole) -> laravel::Result<()> {
    if User::first_where(User::email.eq(email)).await?.is_none() {
        create!(User {
            name,
            email,
            email_verified_at: laravel::now(),
            password: "password",
            role,
            is_active: true,
        })
        .await?;
    }

    Ok(())
}
