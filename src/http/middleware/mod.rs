mod auth_guards;

use laravel::http::{Next, Request, Response, middleware};

pub use auth_guards::{require_active_user, require_two_factor_enrolled};

const CSP_POLICY: &str = "default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; script-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'";

#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let response = next.run(request).await;

    response
        .with_header("x-frame-options", "DENY")
        .with_header("x-content-type-options", "nosniff")
        .with_header("referrer-policy", "no-referrer")
        .with_header("content-security-policy", CSP_POLICY)
}
