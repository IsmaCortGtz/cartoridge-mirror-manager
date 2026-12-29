use laravel::auth::Authenticated;
use laravel::http::{NoContent, StatusCode};
use laravel::model::{create, update};
use laravel::prelude::*;
use laravel::validation::Sometimes;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::actions::audit::{self, AuditEntry};
use crate::actions::mirror_index;
use crate::models::{Mirror, MirrorAccessMode, MirrorPolicy, User};

#[laravel::input]
#[validate(authenticated)]
pub struct CreateMirrorInput {
    #[transform(lowercase)]
    #[validate(required, min_length(2), max_length(64), unique(Mirror::slug))]
    slug: String,
    #[validate(required, max_length(128))]
    name: String,
    description: Option<String>,
    #[validate(max_length(512))]
    public_url: Option<String>,
    manifest_schema: Option<String>,
    #[serde(default)]
    is_default: bool,
    access_mode: Option<MirrorAccessMode>,
    #[validate(max_length(64))]
    read_token_header: Option<String>,
    read_token: Option<String>,
    allow_unsigned_uploads: Option<bool>,
    default_sign_uploads: Option<bool>,
    max_archive_bytes: Option<i64>,
    enabled: Option<bool>,
}

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateMirrorInput {
    #[validate(required, max_length(128))]
    name: Sometimes<String>,
    description: Sometimes<Option<String>>,
    #[validate(max_length(512))]
    public_url: Sometimes<Option<String>>,
    manifest_schema: Sometimes<Option<String>>,
    is_default: Sometimes<bool>,
    access_mode: Sometimes<MirrorAccessMode>,
    #[validate(max_length(64))]
    read_token_header: Sometimes<String>,
    read_token: Sometimes<Option<String>>,
    allow_unsigned_uploads: Sometimes<bool>,
    default_sign_uploads: Sometimes<bool>,
    max_archive_bytes: Sometimes<i64>,
    enabled: Sometimes<bool>,
}

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Json<Value>> {
    actor.authorize(MirrorPolicy::view_any, ()).await?;

    let mirrors = Mirror::query().order_by(Mirror::id.asc()).get().await?;
    Ok(Json(json!({ "mirrors": mirrors })))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    input: ValidRequest<CreateMirrorInput>,
) -> laravel::Result<Response> {
    actor.authorize(MirrorPolicy::create, ()).await?;

    let (form, request) = input.into_parts();

    if form.is_default {
        clear_default_mirrors().await?;
    }

    let access_mode = form.access_mode.unwrap_or(MirrorAccessMode::Public);
    let (plain_token, token_hash) = match (access_mode, form.read_token) {
        (MirrorAccessMode::Token, Some(raw)) if !raw.trim().is_empty() => {
            let trimmed = raw.trim().to_owned();
            let hash = hash_token(&trimmed);
            (Some(trimmed), Some(hash))
        }
        (MirrorAccessMode::Token, _) => {
            let generated = generate_token();
            let hash = hash_token(&generated);
            (Some(generated), Some(hash))
        }
        (MirrorAccessMode::Public, _) => (None, None),
    };

    let manifest_schema = match normalize_and_validate_schema(form.manifest_schema) {
        Ok(schema) => schema,
        Err(msg) => return Ok(schema_error_response(&msg)),
    };

    let mirror = create!(Mirror {
        slug: &form.slug,
        name: &form.name,
        description: form.description,
        public_url: form.public_url,
        manifest_schema,
        is_default: form.is_default,
        access_mode,
        read_token_hash: token_hash,
        read_token_header: form.read_token_header.unwrap_or_else(|| "Authorization".to_owned()),
        allow_unsigned_uploads: form.allow_unsigned_uploads.unwrap_or(true),
        default_sign_uploads: form.default_sign_uploads.unwrap_or(false),
        max_archive_bytes: form.max_archive_bytes.unwrap_or(268_435_456),
        enabled: form.enabled.unwrap_or(true),
    })
    .await?;

    let target_id = mirror.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&actor),
        action: "mirror.created",
        target_type: Some("mirror"),
        target_id: Some(&target_id),
        metadata: json!({ "slug": &mirror.slug, "access_mode": mirror.access_mode }),
        ip_address: Some(request.ip()),
    })
    .await?;

    let mut body = json!({ "mirror": mirror });
    if let Some(token) = plain_token {
        body["plain_read_token"] = json!(token);
    }

    let mut response = Json(body).into_response();
    *response.status_mut() = StatusCode::CREATED;
    Ok(response)
}

pub async fn show(Authenticated(actor): Authenticated<User>, mirror: Mirror) -> laravel::Result<Json<Value>> {
    actor.authorize(MirrorPolicy::view, &mirror).await?;

    Ok(Json(json!({ "mirror": mirror })))
}

pub async fn update_mirror(
    Authenticated(actor): Authenticated<User>,
    mut mirror: Mirror,
    input: ValidRequest<UpdateMirrorInput>,
) -> laravel::Result<Response> {
    actor.authorize(MirrorPolicy::update, &mirror).await?;

    let (form, request) = input.into_parts();
    let mut plain_token: Option<String> = None;

    if let Sometimes::Present(true) = form.is_default {
        clear_default_mirrors().await?;
    }

    if let Sometimes::Present(name) = form.name {
        update!(mirror { name }).await?;
    }
    if let Sometimes::Present(description) = form.description {
        update!(mirror { description }).await?;
    }
    if let Sometimes::Present(public_url) = form.public_url {
        update!(mirror { public_url }).await?;
    }
    if let Sometimes::Present(raw_schema) = form.manifest_schema {
        let manifest_schema = match normalize_and_validate_schema(raw_schema) {
            Ok(schema) => schema,
            Err(msg) => return Ok(schema_error_response(&msg)),
        };
        update!(mirror { manifest_schema }).await?;
    }
    if let Sometimes::Present(is_default) = form.is_default {
        update!(mirror { is_default }).await?;
    }
    if let Sometimes::Present(access_mode) = form.access_mode {
        update!(mirror { access_mode }).await?;
        if access_mode == MirrorAccessMode::Public {
            update!(mirror { read_token_hash: None }).await?;
        }
    }
    if let Sometimes::Present(header) = form.read_token_header {
        update!(mirror {
            read_token_header: header
        })
        .await?;
    }
    if let Sometimes::Present(raw_token) = form.read_token {
        match raw_token {
            Some(token) if !token.trim().is_empty() => {
                let trimmed = token.trim().to_owned();
                let hash = hash_token(&trimmed);
                update!(mirror {
                    read_token_hash: Some(hash)
                })
                .await?;
                plain_token = Some(trimmed);
            }
            _ => {
                if mirror.access_mode == MirrorAccessMode::Token {
                    let generated = generate_token();
                    let hash = hash_token(&generated);
                    update!(mirror {
                        read_token_hash: Some(hash)
                    })
                    .await?;
                    plain_token = Some(generated);
                } else {
                    update!(mirror { read_token_hash: None }).await?;
                }
            }
        }
    }
    if let Sometimes::Present(allow_unsigned_uploads) = form.allow_unsigned_uploads {
        update!(mirror { allow_unsigned_uploads }).await?;
    }
    if let Sometimes::Present(default_sign_uploads) = form.default_sign_uploads {
        update!(mirror { default_sign_uploads }).await?;
    }
    if let Sometimes::Present(max_archive_bytes) = form.max_archive_bytes {
        update!(mirror { max_archive_bytes }).await?;
    }
    if let Sometimes::Present(enabled) = form.enabled {
        update!(mirror { enabled }).await?;
    }

    let target_id = mirror.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&actor),
        action: "mirror.updated",
        target_type: Some("mirror"),
        target_id: Some(&target_id),
        metadata: json!({ "slug": &mirror.slug }),
        ip_address: Some(request.ip()),
    })
    .await?;

    let _ = mirror_index::invalidate_mirror_cache(mirror.id).await;

    let mut body = json!({ "mirror": mirror });
    if let Some(token) = plain_token {
        body["plain_read_token"] = json!(token);
    }

    Ok(Json(body).into_response())
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    mirror: Mirror,
    request: Request,
) -> laravel::Result<NoContent> {
    actor.authorize(MirrorPolicy::delete, &mirror).await?;

    let target_id = mirror.id.to_string();
    let mirror_id = mirror.id;
    let slug = mirror.slug.clone();
    mirror.delete().await?;
    let _ = mirror_index::invalidate_mirror_cache(mirror_id).await;

    audit::record(AuditEntry {
        actor: Some(&actor),
        action: "mirror.deleted",
        target_type: Some("mirror"),
        target_id: Some(&target_id),
        metadata: json!({ "slug": slug }),
        ip_address: Some(request.ip()),
    })
    .await?;

    Ok(NoContent)
}

async fn clear_default_mirrors() -> laravel::Result<()> {
    let defaults = Mirror::query().filter(Mirror::is_default.eq(true)).get().await?;
    for mut existing in defaults {
        update!(existing { is_default: false }).await?;
    }
    Ok(())
}

fn generate_token() -> String {
    use rand_core::{OsRng, RngCore};
    let mut bytes = [0_u8; 32];
    OsRng.fill_bytes(&mut bytes);
    let mut hex = String::with_capacity(64);
    for byte in bytes {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

fn hash_token(token: &str) -> String {
    let digest = Sha256::digest(token.as_bytes());
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

fn schema_error_response(message: &str) -> Response {
    let mut response = Json(json!({
        "message": message,
        "errors": {
            "manifest_schema": [message]
        }
    }))
    .into_response();
    *response.status_mut() = StatusCode::UNPROCESSABLE_ENTITY;
    response
}

fn normalize_and_validate_schema(raw: Option<String>) -> Result<Option<String>, String> {
    let Some(trimmed) = raw.map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };

    let value: Value = serde_json::from_str(&trimmed).map_err(|err| format!("Invalid JSON syntax: {err}"))?;

    if !value.is_object() {
        return Err("Manifest schema must be a JSON object.".to_owned());
    }

    jsonschema::validator_for(&value).map_err(|err| format!("Invalid JSON Schema: {err}"))?;

    Ok(Some(trimmed))
}
