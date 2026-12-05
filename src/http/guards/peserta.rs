use laravel::auth::RequestGuard;
use laravel::container::singleton;
use laravel::prelude::*;
use laravel::str::Uuid;
use sha2::{Digest, Sha256};

use crate::models::{Student, StudentStatus};

pub const STUDENT_COOKIE: &str = "diniyah_exam_token";

pub fn hash_session_token(raw: &str) -> String {
    hex::encode(Sha256::digest(raw.as_bytes()))
}

pub fn generate_session_token() -> String {
    let mut bytes = [0u8; 32];
    rand::fill(&mut bytes);
    hex::encode(bytes)
}

#[singleton]
pub struct PesertaGuard;

impl PesertaGuard {
    pub async fn resolve_student(request: &Request) -> laravel::Result<Option<Student>> {
        let token_value = request
            .cookie(STUDENT_COOKIE)
            .or_else(|| request.bearer_token().map(str::to_owned));

        let Some(raw_cookie) = token_value else {
            return Ok(None);
        };

        let Some((id_str, raw_token)) = raw_cookie.split_once('|') else {
            return Ok(None);
        };

        let Ok(student_id) = id_str.parse::<Uuid>() else {
            return Ok(None);
        };

        if raw_token.is_empty() {
            return Ok(None);
        }

        let token_hash = hash_session_token(raw_token);

        Student::query()
            .filter(Student::id.eq(student_id))
            .filter(Student::session_token_hash.eq(token_hash))
            .filter(Student::status.eq(StudentStatus::Active))
            .filter(Student::deleted_at.is_null())
            .first()
            .await
    }
}

impl RequestGuard for PesertaGuard {
    type User = Student;

    async fn user(&self, request: &Request) -> laravel::Result<Option<Student>> {
        Self::resolve_student(request).await
    }
}
