use laravel::auth::{Auth, Authenticated, TwoFactor};
use laravel::hash::Password;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

use crate::actions::audit::{self, AuditEntry};
use crate::http::handlers::auth::user_summary;
use crate::models::User;

#[laravel::input]
#[validate(anyone)]
pub struct ChallengeInput {
    #[validate(required)]
    code: Password,
}

#[laravel::input]
#[validate(authenticated)]
pub struct ConfirmTwoFactorInput {
    #[validate(required)]
    code: Password,
}

pub async fn challenge(
    two_factor: TwoFactor<User>,
    auth: Auth<User>,
    input: ValidRequest<ChallengeInput>,
) -> laravel::Result<Json<Value>> {
    let (form, request) = input.into_parts();

    two_factor.challenge(&form.code).await?;

    let user = auth.user().await?.or_abort(401)?;
    let target_id = user.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&user),
        action: "auth.two_factor_verified",
        target_type: Some("user"),
        target_id: Some(&target_id),
        metadata: json!({}),
        ip_address: Some(request.ip()),
    })
    .await?;

    Ok(Json(json!({ "user": user_summary(&user) })))
}

pub async fn show(
    Authenticated(user): Authenticated<User>,
    two_factor: TwoFactor<User>,
) -> laravel::Result<Json<Value>> {
    let pending = match two_factor.pending()? {
        Some(setup) => Some(json!({
            "qrCode": setup.qr_code_svg()?,
            "key": setup.secret(),
        })),
        None => None,
    };

    Ok(Json(json!({
        "enabled": user.has_two_factor(),
        "pending": pending,
    })))
}

pub async fn enable(two_factor: TwoFactor<User>) -> laravel::Result<Json<Value>> {
    two_factor.enable().await?;

    let setup = two_factor
        .pending()?
        .expect("pending two-factor setup must exist after enable");

    Ok(Json(json!({
        "qrCode": setup.qr_code_svg()?,
        "key": setup.secret(),
    })))
}

pub async fn confirm(
    Authenticated(user): Authenticated<User>,
    two_factor: TwoFactor<User>,
    input: ValidRequest<ConfirmTwoFactorInput>,
) -> laravel::Result<Json<Value>> {
    let (form, request) = input.into_parts();

    two_factor.confirm(&form.code).await?;

    let updated = User::find_or_fail(user.id).await?;
    let recovery_codes = updated
        .two_factor
        .as_ref()
        .map(|credentials| credentials.recovery_codes())
        .unwrap_or_default();

    let target_id = updated.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&updated),
        action: "2fa.enrolled",
        target_type: Some("user"),
        target_id: Some(&target_id),
        metadata: json!({}),
        ip_address: Some(request.ip()),
    })
    .await?;

    Ok(Json(json!({
        "enabled": true,
        "recoveryCodes": recovery_codes,
    })))
}

pub async fn regenerate_recovery_codes(
    Authenticated(user): Authenticated<User>,
    two_factor: TwoFactor<User>,
    request: Request,
) -> laravel::Result<Json<Value>> {
    two_factor.regenerate_recovery_codes().await?;

    let updated = User::find_or_fail(user.id).await?;
    let recovery_codes = updated
        .two_factor
        .as_ref()
        .map(|credentials| credentials.recovery_codes())
        .unwrap_or_default();

    let target_id = updated.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&updated),
        action: "2fa.recovery_codes_regenerated",
        target_type: Some("user"),
        target_id: Some(&target_id),
        metadata: json!({}),
        ip_address: Some(request.ip()),
    })
    .await?;

    Ok(Json(json!({
        "recoveryCodes": recovery_codes,
    })))
}
