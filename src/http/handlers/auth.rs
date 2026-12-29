use laravel::auth::{Auth, Authenticated};
use laravel::hash::Password;
use laravel::http::NoContent;
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{ValidRequest, invalid};
use serde_json::{Value, json};

use crate::actions::audit::{self, AuditEntry};
use crate::models::User;
use crate::support::password_policy::validate_strong_password;

#[laravel::input]
#[validate(anyone)]
pub struct LoginInput {
    #[transform(lowercase)]
    #[validate(required)]
    username: String,
    #[validate(required)]
    password: Password,
    #[serde(default)]
    remember: bool,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmPasswordInput {
    #[validate(required)]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdatePasswordInput {
    #[validate(required, current_password)]
    current_password: Password,
    #[validate(required, min_length(12), confirmed)]
    password: Password,
}

pub fn user_summary(user: &User) -> Value {
    json!({
        "id": user.id,
        "username": user.username,
        "display_name": user.display_name,
        "role": user.role,
        "has_two_factor": user.has_two_factor(),
        "requires_two_factor_setup": !user.has_two_factor(),
        "must_change_password": user.must_change_password,
        "disabled_at": user.disabled_at,
    })
}

pub async fn login(auth: Auth<User>, input: ValidRequest<LoginInput>) -> laravel::Result<Json<Value>> {
    let (form, request) = input.into_parts();
    let ip_address = Some(request.ip());

    let Some(user) = auth.validate(&form.username, &form.password).await? else {
        invalid!(username => "These credentials do not match our records.");
    };

    if user.is_disabled() {
        let target_id = user.id.to_string();
        audit::record(AuditEntry {
            actor: Some(&user),
            action: "auth.login_blocked",
            target_type: Some("user"),
            target_id: Some(&target_id),
            metadata: json!({ "reason": "account_disabled" }),
            ip_address,
        })
        .await?;

        invalid!(username => "This account has been disabled.");
    }

    auth.login(&user).with_two_factor().remember(form.remember).await?;

    if !auth.check().await? {
        return Ok(Json(json!({ "two_factor": true })));
    }

    let target_id = user.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&user),
        action: "auth.login",
        target_type: Some("user"),
        target_id: Some(&target_id),
        metadata: json!({ "two_factor_enrolled": user.has_two_factor() }),
        ip_address,
    })
    .await?;

    Ok(Json(json!({
        "two_factor": false,
        "user": user_summary(&user),
    })))
}

pub async fn me(Authenticated(user): Authenticated<User>) -> Json<Value> {
    Json(json!({ "user": user_summary(&user) }))
}

pub async fn logout(
    Authenticated(user): Authenticated<User>,
    auth: Auth<User>,
    request: Request,
) -> laravel::Result<NoContent> {
    let target_id = user.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&user),
        action: "auth.logout",
        target_type: Some("user"),
        target_id: Some(&target_id),
        metadata: json!({}),
        ip_address: Some(request.ip()),
    })
    .await?;

    auth.logout().await?;

    Ok(NoContent)
}

pub async fn confirm_password(
    auth: Auth<User>,
    Valid(form): Valid<ConfirmPasswordInput>,
) -> laravel::Result<NoContent> {
    auth.confirm_password(&form.password).await?;

    Ok(NoContent)
}

pub async fn update_password(
    Authenticated(mut user): Authenticated<User>,
    auth: Auth<User>,
    input: ValidRequest<UpdatePasswordInput>,
) -> laravel::Result<NoContent> {
    let (form, request) = input.into_parts();

    if let Err(msg) = validate_strong_password(form.password.as_str()) {
        invalid!(password => msg);
    }
    if form.password.as_str() == form.current_password.as_str() {
        invalid!(password => "New password must be different from your current password.");
    }

    auth.update_password(&form.password).await?;

    if user.must_change_password {
        update!(user {
            must_change_password: false
        })
        .await?;
    }

    let target_id = user.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&user),
        action: "auth.password_changed",
        target_type: Some("user"),
        target_id: Some(&target_id),
        metadata: json!({}),
        ip_address: Some(request.ip()),
    })
    .await?;

    Ok(NoContent)
}
