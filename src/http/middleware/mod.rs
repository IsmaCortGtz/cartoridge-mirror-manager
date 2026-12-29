mod auth_guards;

use laravel::http::{Next, Request, Response, middleware};

pub use auth_guards::{require_active_user, require_password_changed, require_two_factor_enrolled};

const CSP_POLICY: &str = "default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline'; script-src 'self'; frame-ancestors 'none'; base-uri 'self'; form-action 'self'";
const DEV_CSP_POLICY: &str = "default-src 'self'; img-src 'self' data:; style-src 'self' 'unsafe-inline' http://localhost:5173 http://127.0.0.1:5173; script-src 'self' 'unsafe-inline' http://localhost:5173 http://127.0.0.1:5173; connect-src 'self' http://localhost:5173 http://127.0.0.1:5173 ws://localhost:5173 ws://127.0.0.1:5173; frame-ancestors 'none'; base-uri 'self'; form-action 'self'";

fn csp_policy() -> &'static str {
    let is_testing = std::env::var("APP_ENV").ok().as_deref() == Some("testing");
    if !is_testing && std::path::Path::new("public/hot").exists() {
        DEV_CSP_POLICY
    } else {
        CSP_POLICY
    }
}

#[middleware]
pub async fn security_headers(request: Request, next: Next) -> Response {
    let response = next.run(request).await;

    response
        .with_header("x-frame-options", "DENY")
        .with_header("x-content-type-options", "nosniff")
        .with_header("referrer-policy", "no-referrer")
        .with_header("content-security-policy", csp_policy())
}
