use laravel::auth::Auth;
use laravel::http::{Next, StatusCode, middleware};
use laravel::prelude::*;
use serde_json::json;

use crate::models::User;

#[middleware]
pub async fn require_active_user(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if let Some(user) = auth.user().await?
        && user.is_disabled()
    {
        auth.logout().await?;
        let mut response = Json(json!({
            "error": "account_disabled",
            "message": "This account has been disabled.",
        }))
        .into_response();
        *response.status_mut() = StatusCode::FORBIDDEN;
        return Ok(response);
    }

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_password_changed(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if let Some(user) = auth.user().await?
        && user.must_change_password
    {
        let mut response = Json(json!({
            "error": "password_change_required",
            "message": "You must change your password before continuing.",
        }))
        .into_response();
        *response.status_mut() = StatusCode::FORBIDDEN;
        return Ok(response);
    }

    Ok(next.run(request).await)
}

#[middleware]
pub async fn require_two_factor_enrolled(auth: Auth<User>, request: Request, next: Next) -> laravel::Result<Response> {
    if let Some(user) = auth.user().await?
        && !user.has_two_factor()
    {
        let mut response = Json(json!({
            "error": "two_factor_enrollment_required",
            "message": "Two-factor authentication enrollment is required.",
        }))
        .into_response();
        *response.status_mut() = StatusCode::FORBIDDEN;
        return Ok(response);
    }

    Ok(next.run(request).await)
}
