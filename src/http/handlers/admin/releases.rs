use laravel::auth::Authenticated;
use laravel::http::{NoContent, StatusCode, UploadedFile};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::ValidRequest;
use serde_json::{Value, json};

use crate::actions::audit::{self, AuditEntry};
use crate::actions::mirror_index;
use crate::actions::packages::{IngestError, IngestOptions, ingest_release};
use crate::models::{Extension, ExtensionRelease, ExtensionReleasePolicy, Mirror, User};
use crate::support::mirror_storage;

#[laravel::input]
#[validate(authenticated)]
pub struct UploadReleaseInput {
    #[validate(required)]
    archive: UploadedFile,
    changelog: Option<String>,
    #[serde(default)]
    sign_if_unsigned: bool,
}

pub async fn index(Authenticated(actor): Authenticated<User>, extension: Extension) -> laravel::Result<Json<Value>> {
    actor.authorize(ExtensionReleasePolicy::view_any, ()).await?;

    let releases = ExtensionRelease::query()
        .filter(ExtensionRelease::extension_id.eq(extension.id))
        .order_by(ExtensionRelease::id.desc())
        .get()
        .await?;

    Ok(Json(json!({ "releases": releases })))
}

pub async fn store(
    Authenticated(actor): Authenticated<User>,
    mirror: Mirror,
    input: ValidRequest<UploadReleaseInput>,
) -> laravel::Result<Response> {
    actor.authorize(ExtensionReleasePolicy::create, ()).await?;

    let (form, request) = input.into_parts();
    let zip_bytes = form.archive.bytes().await?;

    let result = ingest_release(IngestOptions {
        mirror: &mirror,
        actor: &actor,
        zip_bytes,
        changelog: form.changelog,
        sign_if_unsigned: form.sign_if_unsigned,
        ip_address: Some(request.ip()),
    })
    .await;

    match result {
        Ok(ingested) => {
            let mut response = Json(json!({
                "extension": ingested.extension,
                "release": ingested.release,
                "generated_key_id": ingested.generated_key.map(|key| key.id),
            }))
            .into_response();
            *response.status_mut() = StatusCode::CREATED;
            Ok(response)
        }
        Err(IngestError::Framework(err)) => Err(err),
        Err(err) => {
            let status = match &err {
                IngestError::DuplicateVersion(_) => StatusCode::CONFLICT,
                IngestError::UnsignedNotAllowed => StatusCode::UNPROCESSABLE_ENTITY,
                _ => StatusCode::UNPROCESSABLE_ENTITY,
            };
            let mut response = Json(json!({ "error": err.to_string() })).into_response();
            *response.status_mut() = status;
            Ok(response)
        }
    }
}

pub async fn deprecate(
    Authenticated(actor): Authenticated<User>,
    mut release: ExtensionRelease,
    request: Request,
) -> laravel::Result<Json<Value>> {
    actor.authorize(ExtensionReleasePolicy::update, &release).await?;

    update!(release { deprecated: true }).await?;

    let target_id = release.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&actor),
        action: "release.deprecated",
        target_type: Some("extension_release"),
        target_id: Some(&target_id),
        metadata: json!({ "version": &release.version }),
        ip_address: Some(request.ip()),
    })
    .await?;

    if let Some(ext) = Extension::find(release.extension_id).await? {
        let _ = mirror_index::invalidate_mirror_cache(ext.mirror_id).await;
    }

    Ok(Json(json!({ "release": release })))
}

pub async fn undeprecate(
    Authenticated(actor): Authenticated<User>,
    mut release: ExtensionRelease,
    request: Request,
) -> laravel::Result<Json<Value>> {
    actor.authorize(ExtensionReleasePolicy::update, &release).await?;

    update!(release { deprecated: false }).await?;

    let target_id = release.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&actor),
        action: "release.undeprecated",
        target_type: Some("extension_release"),
        target_id: Some(&target_id),
        metadata: json!({ "version": &release.version }),
        ip_address: Some(request.ip()),
    })
    .await?;

    if let Some(ext) = Extension::find(release.extension_id).await? {
        let _ = mirror_index::invalidate_mirror_cache(ext.mirror_id).await;
    }

    Ok(Json(json!({ "release": release })))
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    release: ExtensionRelease,
    request: Request,
) -> laravel::Result<NoContent> {
    actor.authorize(ExtensionReleasePolicy::delete, &release).await?;

    let disk = mirror_storage::disk()?;
    let _ = disk.delete(&release.archive_path).await;

    let target_id = release.id.to_string();
    let extension_id = release.extension_id;
    let version = release.version.clone();
    release.delete().await?;
    if let Some(ext) = Extension::find(extension_id).await? {
        let _ = mirror_index::invalidate_mirror_cache(ext.mirror_id).await;
    }

    audit::record(AuditEntry {
        actor: Some(&actor),
        action: "release.deleted",
        target_type: Some("extension_release"),
        target_id: Some(&target_id),
        metadata: json!({ "version": version }),
        ip_address: Some(request.ip()),
    })
    .await?;

    Ok(NoContent)
}
