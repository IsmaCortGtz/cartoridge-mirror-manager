use laravel::auth::Authenticated;
use laravel::http::{NoContent, StatusCode};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::{Sometimes, ValidRequest, invalid};
use serde_json::{Value, json};

use crate::actions::audit::{self, AuditEntry};
use crate::actions::mirror_index;
use crate::actions::packages::signing;
use crate::models::{Mirror, SigningKey, SigningKeyPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CreateSigningKeyInput {
    #[validate(required, max_length(128))]
    label: String,
    #[serde(default)]
    generate: bool,
    public_key: Option<String>,
    extension_id: Option<i64>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateSigningKeyInput {
    #[validate(required, max_length(128))]
    label: Sometimes<String>,
    enabled: Sometimes<bool>,
}

pub async fn index(Authenticated(actor): Authenticated<User>, mirror: Mirror) -> laravel::Result<Json<Value>> {
    actor.authorize(SigningKeyPolicy::view_any, ()).await?;

    let keys = SigningKey::query()
        .filter(SigningKey::mirror_id.eq(mirror.id))
        .order_by(SigningKey::id.asc())
        .get()
        .await?;

    let payload: Vec<Value> = keys
        .iter()
        .map(|key| {
            json!({
                "id": key.id,
                "mirror_id": key.mirror_id,
                "extension_id": key.extension_id,
                "label": key.label,
                "public_key": key.public_key,
                "fingerprint": key.fingerprint,
                "enabled": key.enabled,
                "server_managed": key.is_server_managed(),
                "created_at": key.created_at,
            })
        })
        .collect();

    Ok(Json(json!({ "signing_keys": payload })))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    mirror: Mirror,
    input: ValidRequest<CreateSigningKeyInput>,
) -> laravel::Result<Response> {
    actor.authorize(SigningKeyPolicy::create, ()).await?;

    let (form, request) = input.into_parts();

    let (public_key, encrypted_private_key, fingerprint, action) = if form.generate {
        let generated = signing::generate_keypair();
        (
            generated.public_key,
            Some(generated.private_key_base64),
            generated.fingerprint,
            "signing_key.generated",
        )
    } else {
        let Some(raw_pub) = form.public_key.as_deref() else {
            invalid!(public_key => "A public key is required when generate is false.");
        };
        let fp = match signing::compute_fingerprint(raw_pub) {
            Ok(fp) => fp,
            Err(err) => invalid!(public_key => err.to_string()),
        };
        (raw_pub.trim().to_owned(), None, fp, "signing_key.pinned")
    };

    let key = create!(SigningKey {
        mirror_id: mirror.id,
        extension_id: form.extension_id,
        label: &form.label,
        public_key: &public_key,
        encrypted_private_key,
        fingerprint: &fingerprint,
    })
    .await?;

    let target_id = key.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&actor),
        action,
        target_type: Some("signing_key"),
        target_id: Some(&target_id),
        metadata: json!({
            "mirror_id": mirror.id,
            "fingerprint": &key.fingerprint,
            "server_managed": key.is_server_managed(),
        }),
        ip_address: Some(request.ip()),
    })
    .await?;

    let _ = mirror_index::invalidate_mirror_cache(mirror.id).await;

    let mut response = Json(json!({
        "signing_key": {
            "id": key.id,
            "mirror_id": key.mirror_id,
            "extension_id": key.extension_id,
            "label": key.label,
            "public_key": key.public_key,
            "fingerprint": key.fingerprint,
            "enabled": key.enabled,
            "server_managed": key.is_server_managed(),
            "created_at": key.created_at,
        }
    }))
    .into_response();
    *response.status_mut() = StatusCode::CREATED;
    Ok(response)
}

pub async fn update_key(
    Authenticated(actor): Authenticated<User>,
    mut signing_key: SigningKey,
    input: ValidRequest<UpdateSigningKeyInput>,
) -> laravel::Result<Json<Value>> {
    actor.authorize(SigningKeyPolicy::update, &signing_key).await?;

    let (form, request) = input.into_parts();
    if let Sometimes::Present(label) = form.label {
        update!(signing_key { label }).await?;
    }
    if let Sometimes::Present(enabled) = form.enabled {
        update!(signing_key { enabled }).await?;
    }

    let target_id = signing_key.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&actor),
        action: "signing_key.updated",
        target_type: Some("signing_key"),
        target_id: Some(&target_id),
        metadata: json!({ "enabled": signing_key.enabled }),
        ip_address: Some(request.ip()),
    })
    .await?;

    let _ = mirror_index::invalidate_mirror_cache(signing_key.mirror_id).await;

    Ok(Json(json!({
        "signing_key": {
            "id": signing_key.id,
            "mirror_id": signing_key.mirror_id,
            "extension_id": signing_key.extension_id,
            "label": signing_key.label,
            "public_key": signing_key.public_key,
            "fingerprint": signing_key.fingerprint,
            "enabled": signing_key.enabled,
            "server_managed": signing_key.is_server_managed(),
        }
    })))
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    signing_key: SigningKey,
    request: Request,
) -> laravel::Result<NoContent> {
    actor.authorize(SigningKeyPolicy::delete, &signing_key).await?;

    let target_id = signing_key.id.to_string();
    let mirror_id = signing_key.mirror_id;
    let fingerprint = signing_key.fingerprint.clone();
    signing_key.delete().await?;
    let _ = mirror_index::invalidate_mirror_cache(mirror_id).await;

    audit::record(AuditEntry {
        actor: Some(&actor),
        action: "signing_key.deleted",
        target_type: Some("signing_key"),
        target_id: Some(&target_id),
        metadata: json!({ "fingerprint": fingerprint }),
        ip_address: Some(request.ip()),
    })
    .await?;

    Ok(NoContent)
}
