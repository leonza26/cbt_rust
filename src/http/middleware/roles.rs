use laravel::auth::{Authenticate, Authenticated};
use laravel::http::{Next, middleware};
use laravel::prelude::*;

use crate::http::guards::{PesertaGuard, STUDENT_COOKIE};
use crate::models::{User, UserRole};

#[middleware]
pub async fn ensure_active_staff(
    user: Authenticated<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if !user.is_active || user.deleted_at.is_some() {
        laravel::abort!(403, "Akun staf Anda tidak aktif.");
    }

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_admin(
    user: Authenticated<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if !user.is_active || user.deleted_at.is_some() || user.role != UserRole::Admin {
        laravel::abort!(403, "Akses khusus Administrator.");
    }

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_proktor_or_admin(
    user: Authenticated<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if !user.is_active || user.deleted_at.is_some() || !user.role.can_proctor() {
        laravel::abort!(403, "Akses khusus Administrator atau Proktor.");
    }

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_guru_or_admin(
    user: Authenticated<User>,
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if !user.is_active || user.deleted_at.is_some() || !user.role.can_author() {
        laravel::abort!(403, "Akses khusus Administrator atau Guru.");
    }

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_student_page(request: Request, next: Next) -> laravel::Result<Response> {
    let expects_json = request.expects_json();

    match Authenticate::via::<PesertaGuard>().handle(request, next).await {
        Ok(response) => Ok(response),
        Err(error) if error.status() == StatusCode::UNAUTHORIZED && !expects_json => Ok(
            Redirect::to("/exam/login")
                .without_cookie(STUDENT_COOKIE)
                .into_response(),
        ),
        Err(error) => Err(error),
    }
}
