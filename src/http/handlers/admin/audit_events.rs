use laravel::auth::Authenticated;
use laravel::prelude::*;
use serde_json::{Value, json};

use crate::models::{AuditEvent, AuditEventPolicy, User};

pub async fn index(Authenticated(actor): Authenticated<User>) -> laravel::Result<Json<Value>> {
    actor.authorize(AuditEventPolicy::view_any, ()).await?;

    let events = AuditEvent::query()
        .order_by(AuditEvent::id.desc())
        .limit(100)
        .get()
        .await?;

    Ok(Json(json!({ "audit_events": events })))
}
