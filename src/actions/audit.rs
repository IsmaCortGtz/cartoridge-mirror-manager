use std::net::IpAddr;

use laravel::model::create;

use crate::models::{AuditEvent, User};

pub struct AuditEntry<'a> {
    pub actor: Option<&'a User>,
    pub action: &'a str,
    pub target_type: Option<&'a str>,
    pub target_id: Option<&'a str>,
    pub metadata: serde_json::Value,
    pub ip_address: Option<IpAddr>,
}

pub async fn record(entry: AuditEntry<'_>) -> laravel::Result<AuditEvent> {
    create!(AuditEvent {
        actor_user_id: entry.actor.map(|user| user.id),
        action: entry.action,
        target_type: entry.target_type,
        target_id: entry.target_id,
        metadata: entry.metadata,
        ip_address: entry.ip_address,
        created_at: laravel::now(),
    })
    .await
}
