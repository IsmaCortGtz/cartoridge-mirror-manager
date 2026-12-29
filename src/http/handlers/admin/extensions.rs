use laravel::auth::Authenticated;
use laravel::http::{NoContent, header};
use laravel::model::update;
use laravel::prelude::*;
use laravel::validation::{Sometimes, ValidRequest};
use serde_json::{Value, json};

use crate::actions::audit::{self, AuditEntry};
use crate::actions::mirror_index;
use crate::models::{Extension, ExtensionPolicy, ExtensionRelease, Mirror, User};
use crate::support::mirror_storage;

#[laravel::input]
#[validate(authenticated)]
pub struct UpdateExtensionInput {
    #[validate(required, max_length(128))]
    name: Sometimes<String>,
    description: Sometimes<Option<String>>,
    published: Sometimes<bool>,
}

pub async fn index(Authenticated(actor): Authenticated<User>, mirror: Mirror) -> laravel::Result<Json<Value>> {
    actor.authorize(ExtensionPolicy::view_any, ()).await?;

    let extensions = Extension::query()
        .filter(Extension::mirror_id.eq(mirror.id))
        .order_by(Extension::name.asc())
        .get()
        .await?;

    Ok(Json(json!({ "extensions": extensions })))
}

pub async fn show(Authenticated(actor): Authenticated<User>, extension: Extension) -> laravel::Result<Json<Value>> {
    actor.authorize(ExtensionPolicy::view, &extension).await?;

    let releases = ExtensionRelease::query()
        .filter(ExtensionRelease::extension_id.eq(extension.id))
        .order_by(ExtensionRelease::id.desc())
        .get()
        .await?;

    Ok(Json(json!({
        "extension": extension,
        "releases": releases,
    })))
}

pub async fn icon(Authenticated(actor): Authenticated<User>, extension: Extension) -> laravel::Result<Response> {
    actor.authorize(ExtensionPolicy::view, &extension).await?;

    let path = extension.icon_path.as_deref().or_abort(404)?;
    let bytes = match mirror_storage::disk()?.get(path).await {
        Ok(data) => data,
        Err(err) if err.is::<laravel::storage::NotFound>() => return Err(laravel::abort(404)),
        Err(err) => return Err(err),
    };

    let content_type = match path.rsplit('.').next().map(str::to_ascii_lowercase).as_deref() {
        Some("webp") => "image/webp",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    };

    Ok(Response::new(bytes)
        .with_header(header::CONTENT_TYPE.as_str(), content_type)
        .with_header(header::CACHE_CONTROL.as_str(), "private, max-age=300"))
}

pub async fn update_extension(
    Authenticated(actor): Authenticated<User>,
    mut extension: Extension,
    input: ValidRequest<UpdateExtensionInput>,
) -> laravel::Result<Json<Value>> {
    actor.authorize(ExtensionPolicy::update, &extension).await?;

    let (form, request) = input.into_parts();
    if let Sometimes::Present(name) = form.name {
        update!(extension { name }).await?;
    }
    if let Sometimes::Present(description) = form.description {
        update!(extension { description }).await?;
    }
    if let Sometimes::Present(published) = form.published {
        update!(extension { published }).await?;
    }

    let target_id = extension.id.to_string();
    audit::record(AuditEntry {
        actor: Some(&actor),
        action: "extension.updated",
        target_type: Some("extension"),
        target_id: Some(&target_id),
        metadata: json!({ "extension_id": &extension.extension_id, "published": extension.published }),
        ip_address: Some(request.ip()),
    })
    .await?;

    let _ = mirror_index::invalidate_mirror_cache(extension.mirror_id).await;

    Ok(Json(json!({ "extension": extension })))
}

pub async fn destroy(
    Authenticated(actor): Authenticated<User>,
    extension: Extension,
    request: Request,
) -> laravel::Result<NoContent> {
    actor.authorize(ExtensionPolicy::delete, &extension).await?;

    let releases = ExtensionRelease::query()
        .filter(ExtensionRelease::extension_id.eq(extension.id))
        .get()
        .await?;

    let disk = mirror_storage::disk()?;
    for release in releases {
        let _ = disk.delete(&release.archive_path).await;
    }
    if let Some(cover_path) = &extension.cover_path {
        let _ = disk.delete(cover_path).await;
    }
    if let Some(icon_path) = &extension.icon_path {
        let _ = disk.delete(icon_path).await;
    }

    let target_id = extension.id.to_string();
    let mirror_id = extension.mirror_id;
    let ext_slug = extension.extension_id.clone();
    extension.delete().await?;
    let _ = mirror_index::invalidate_mirror_cache(mirror_id).await;

    audit::record(AuditEntry {
        actor: Some(&actor),
        action: "extension.deleted",
        target_type: Some("extension"),
        target_id: Some(&target_id),
        metadata: json!({ "extension_id": ext_slug }),
        ip_address: Some(request.ip()),
    })
    .await?;

    Ok(NoContent)
}
