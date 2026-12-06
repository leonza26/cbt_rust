use laravel::cookie::{Cookie, SameSite};
use laravel::hash::{self, Password};
use laravel::inertia::{self, Inertia};
use laravel::model::update;
use laravel::prelude::*;
use laravel::rate_limit::{self, Limit};
use laravel::validation::{ValidRequest, invalid};

use crate::http::guards::{
    PesertaGuard, STUDENT_COOKIE, generate_session_token, hash_session_token,
};
use crate::models::{AuditLog, Student, StudentStatus};

#[laravel::input]
#[validate(anyone)]
pub struct StudentLoginInput {
    #[validate(required, max_length(50))]
    pub exam_number: String,
    #[validate(required)]
    pub password: Password,
}

pub async fn show_login(request: Request) -> laravel::Result<Response> {
    if PesertaGuard::resolve_student(&request).await?.is_some() {
        return Ok(Redirect::to("/exam").into_response());
    }

    Ok(inertia::render("Auth/ExamLogin", ()).into_response())
}

pub async fn login(input: ValidRequest<StudentLoginInput>) -> laravel::Result<Response> {
    let exam_number = input.exam_number.trim().to_owned();
    let is_https = input.request().is_secure();
    let ip = input.request().ip().to_string();

    let limit = Limit::per_minute(10);
    let rate_key = format!("student-login:{}|{ip}", exam_number.to_ascii_lowercase());
    rate_limit::check(&rate_key, limit).await??;

    let Some(mut student) = Student::query()
        .filter(Student::exam_number.eq(&exam_number))
        .filter(Student::deleted_at.is_null())
        .first()
        .await?
    else {
        rate_limit::hit(&rate_key, limit).await?;
        invalid!(exam_number => "Nomor ujian atau kata sandi tidak valid.");
    };

    if !hash::check(&input.password, &student.password_hash).await {
        rate_limit::hit(&rate_key, limit).await?;
        invalid!(exam_number => "Nomor ujian atau kata sandi tidak valid.");
    }

    if student.status == StudentStatus::Suspended {
        let detail = student
            .block_reason
            .as_deref()
            .filter(|reason| !reason.is_empty())
            .map(|reason| format!(" ({reason})"))
            .unwrap_or_default();
        invalid!(exam_number => format!(
            "Akun peserta sedang terblokir{detail}. Hubungi proktor ruangan Anda."
        ));
    }

    if student.session_token_hash.is_some() {
        invalid!(exam_number => "Akun peserta sedang aktif di perangkat lain. Hubungi proktor untuk Reset Login.");
    }

    let raw_token = generate_session_token();
    let token_hash = hash_session_token(&raw_token);
    update!(student {
        session_token_hash: Some(token_hash),
    })
    .await?;

    rate_limit::clear(&rate_key).await?;

    AuditLog::record(
        Some(student.id),
        "peserta",
        "student.login",
        "students",
        Some(student.id.to_string()),
        Some(serde_json::json!({ "exam_number": student.exam_number })),
        Some(ip),
    )
    .await?;

    let mut cookie = Cookie::new(STUDENT_COOKIE, format!("{}|{raw_token}", student.id))
        .http_only(true)
        .same_site(SameSite::Lax)
        .max_age(12.hours());
    if is_https {
        cookie = cookie.secure(true);
    }

    Ok(Redirect::to("/exam").with_cookie(cookie).into_response())
}

pub async fn logout(
    Authenticated(mut student): Authenticated<Student>,
    inertia: Inertia,
) -> laravel::Result<Redirect> {
    update!(student {
        session_token_hash: None::<String>,
    })
    .await?;

    inertia.clear_history();

    Ok(Redirect::to("/exam/login").without_cookie(STUDENT_COOKIE))
}
