use laravel::http::{Next, middleware};
use laravel::prelude::*;

/// Adds complementary baseline HTTP security headers alongside Laravel's built-in `SecurityHeaders`.
#[middleware]
pub async fn extra_security_headers(request: Request, next: Next) -> laravel::Result<Response> {
    let response = next.run(request).await;
    Ok(response.with_headers([
        ("referrer-policy", "strict-origin-when-cross-origin"),
        (
            "permissions-policy",
            "camera=(), microphone=(), geolocation=()",
        ),
    ]))
}
