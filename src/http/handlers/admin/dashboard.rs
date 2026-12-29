use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{AuditEvent, Extension, ExtensionRelease, Mirror, MirrorPolicy, SigningKey, User};

pub async fn show(Authenticated(actor): Authenticated<User>) -> laravel::Result<Json<Value>> {
    actor.authorize(MirrorPolicy::view_any, ()).await?;

    let mirrors_count = Mirror::query().count().await?;
    let extensions_count = Extension::query().count().await?;
    let releases_count = ExtensionRelease::query().count().await?;
    let signing_keys_count = SigningKey::query().count().await?;
    let users_count = User::query().count().await?;
    let downloads_count: i64 = ExtensionRelease::query()
        .get()
        .await?
        .into_iter()
        .map(|release| release.downloads_count)
        .sum();

    let mirrors = Mirror::query().order_by(Mirror::id.asc()).get().await?;

    let recent_audit_events = if actor.is_admin() {
        AuditEvent::query()
            .order_by(AuditEvent::id.desc())
            .limit(10)
            .get()
            .await?
    } else {
        Vec::new()
    };

    Ok(Json(json!({
        "counts": {
            "mirrors": mirrors_count,
            "extensions": extensions_count,
            "releases": releases_count,
            "downloads": downloads_count,
            "signing_keys": signing_keys_count,
            "users": users_count,
        },
        "mirrors": mirrors,
        "recent_audit_events": recent_audit_events,
    })))
}
