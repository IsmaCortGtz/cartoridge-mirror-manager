use laravel::auth::{Authenticated, TwoFactorCredentials};
use laravel::crypt::Encrypted;
use laravel::hash::Password;
use laravel::http::{NoContent, StatusCode};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Sometimes, ValidRequest, invalid};
use serde_json::{Value, json};

use crate::actions::audit::{self, AuditEntry};
use crate::http::handlers::auth::user_summary;
use crate::models::{User, UserPolicy, UserRole};
use crate::support::password_policy::validate_strong_password;

#[laravel::input]
#[validate(authenticated)]
pub struct CreateUserInput {
    #[transform(lowercase)]
    #[validate(required, min_length(3), max_length(64), unique(User::username))]
    username: String,
    #[validate(required, max_length(128))]
    display_name: String,
    role: UserRole,
    #[validate(required, min_length(12))]
    password: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateUserInput {
    #[validate(required, max_length(128))]
    display_name: Sometimes<String>,
    role: Sometimes<UserRole>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ResetPasswordInput {
    #[validate(required, min_length(12))]
    password: Password,
}

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Json<Value>> {
    actor.authorize(UserPolicy::view_any, ()).await?;

    let users = User::query().order_by(User::id.asc()).get().await?;
    let payload: Vec<Value> = users.iter().map(user_summary).collect();

    Ok(Json(json!({ "users": payload })))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    input: ValidRequest<CreateUserInput>,
) -> laravel::Result<Response> {
    actor.authorize(UserPolicy::create, ()).await?;

    let (form, request) = input.into_parts();
    if let Err(msg) = validate_strong_password(form.password.as_str()) {
        invalid!(password => msg);
    }
    let user = create!(User {
        username: &form.username,
        display_name: &form.display_name,
        role: form.role,
        password: &form.password,
        must_change_password: true,
    })
    .await?;

    let target_id = user.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&actor),
        action: "user.created",
        target_type: Some("user"),
        target_id: Some(&target_id),
        metadata: json!({ "username": &user.username, "role": user.role }),
        ip_address: Some(request.ip()),
    })
    .await?;

    let mut response = Json(json!({ "user": user_summary(&user) })).into_response();
    *response.status_mut() = StatusCode::CREATED;
    Ok(response)
}

pub async fn show(Authenticated(actor): Authenticated<User>, target: User) -> laravel::Result<Json<Value>> {
    actor.authorize(UserPolicy::view, &target).await?;

    Ok(Json(json!({ "user": user_summary(&target) })))
}

pub async fn update_user(
    Authenticated(actor): Authenticated<User>,
    mut target: User,
    input: ValidRequest<UpdateUserInput>,
) -> laravel::Result<Json<Value>> {
    actor.authorize(UserPolicy::update, &target).await?;

    let (form, request) = input.into_parts();

    if let Sometimes::Present(next_role) = form.role
        && target.is_admin()
        && target.is_active()
        && next_role != UserRole::Admin
        && count_active_admins().await? <= 1
    {
        invalid!(role => "Cannot demote the last active administrator.");
    }

    if let Sometimes::Present(display_name) = form.display_name {
        update!(target { display_name }).await?;
    }
    if let Sometimes::Present(role) = form.role {
        update!(target { role }).await?;
    }

    let target_id = target.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&actor),
        action: "user.updated",
        target_type: Some("user"),
        target_id: Some(&target_id),
        metadata: json!({ "role": target.role }),
        ip_address: Some(request.ip()),
    })
    .await?;

    Ok(Json(json!({ "user": user_summary(&target) })))
}

pub async fn disable(
    Authenticated(actor): Authenticated<User>,
    mut target: User,
    request: Request,
) -> laravel::Result<Json<Value>> {
    actor.authorize(UserPolicy::disable, &target).await?;

    if target.is_admin() && target.is_active() && count_active_admins().await? <= 1 {
        invalid!(user => "Cannot disable the last active administrator.");
    }

    update!(target {
        disabled_at: Some(laravel::now())
    })
    .await?;

    let target_id = target.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&actor),
        action: "user.disabled",
        target_type: Some("user"),
        target_id: Some(&target_id),
        metadata: json!({}),
        ip_address: Some(request.ip()),
    })
    .await?;

    Ok(Json(json!({ "user": user_summary(&target) })))
}

pub async fn enable(
    Authenticated(actor): Authenticated<User>,
    mut target: User,
    request: Request,
) -> laravel::Result<Json<Value>> {
    actor.authorize(UserPolicy::update, &target).await?;

    update!(target { disabled_at: None }).await?;

    let target_id = target.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&actor),
        action: "user.enabled",
        target_type: Some("user"),
        target_id: Some(&target_id),
        metadata: json!({}),
        ip_address: Some(request.ip()),
    })
    .await?;

    Ok(Json(json!({ "user": user_summary(&target) })))
}

pub async fn reset_password(
    Authenticated(actor): Authenticated<User>,
    mut target: User,
    input: ValidRequest<ResetPasswordInput>,
) -> laravel::Result<NoContent> {
    actor.authorize(UserPolicy::update, &target).await?;

    let (form, request) = input.into_parts();
    if let Err(msg) = validate_strong_password(form.password.as_str()) {
        invalid!(password => msg);
    }
    update!(target {
        password: &form.password,
        must_change_password: true,
    })
    .await?;

    let target_id = target.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&actor),
        action: "user.password_reset",
        target_type: Some("user"),
        target_id: Some(&target_id),
        metadata: json!({}),
        ip_address: Some(request.ip()),
    })
    .await?;

    Ok(NoContent)
}

pub async fn reset_two_factor(
    Authenticated(actor): Authenticated<User>,
    mut target: User,
    request: Request,
) -> laravel::Result<Json<Value>> {
    actor.authorize(UserPolicy::reset_two_factor, &target).await?;

    update!(target {
        two_factor: None::<Encrypted<TwoFactorCredentials>>,
    })
    .await?;

    let target_id = target.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&actor),
        action: "2fa.reset",
        target_type: Some("user"),
        target_id: Some(&target_id),
        metadata: json!({}),
        ip_address: Some(request.ip()),
    })
    .await?;

    Ok(Json(json!({ "user": user_summary(&target) })))
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    target: User,
    request: Request,
) -> laravel::Result<NoContent> {
    actor.authorize(UserPolicy::delete, &target).await?;

    if target.is_admin() && target.is_active() && count_active_admins().await? <= 1 {
        invalid!(user => "Cannot delete the last active administrator.");
    }

    let target_id = target.id.to_string();
    let username = target.username.clone();
    target.delete().await?;

    audit::record(AuditEntry {
        actor: Some(&actor),
        action: "user.deleted",
        target_type: Some("user"),
        target_id: Some(&target_id),
        metadata: json!({ "username": username }),
        ip_address: Some(request.ip()),
    })
    .await?;

    Ok(NoContent)
}

async fn count_active_admins() -> laravel::Result<u64> {
    User::query()
        .filter(User::role.eq(UserRole::Admin) & User::disabled_at.is_null())
        .count()
        .await
}
