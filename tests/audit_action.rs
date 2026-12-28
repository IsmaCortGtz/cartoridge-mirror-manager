use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use app::actions::audit::{self, AuditEntry};
use app::models::{AuditEvent, User};
use laravel::testing::prelude::*;
use serde_json::json;

#[laravel::test]
async fn records_actor_metadata_ip_and_deterministic_timestamp(app: Application) -> laravel::Result<()> {
    let frozen = laravel::now();
    app.travel_to(&frozen);

    let admin = User::factory().admin().create().await?;
    let ipv4 = IpAddr::V4(Ipv4Addr::new(192, 0, 2, 10));

    let event = audit::record(AuditEntry {
        actor: Some(&admin),
        action: "release.published",
        target_type: Some("extension_release"),
        target_id: Some("42"),
        metadata: json!({ "version": "1.2.0" }),
        ip_address: Some(ipv4),
    })
    .await?;

    let loaded = AuditEvent::query()
        .with(AuditEvent::actor)
        .find_or_fail(event.id)
        .await?;
    assert_eq!(loaded.actor_user_id, Some(admin.id));
    assert_eq!(loaded.actor.as_ref().map(|actor| actor.id), Some(admin.id));
    assert_eq!(loaded.action, "release.published");
    assert_eq!(loaded.target_type.as_deref(), Some("extension_release"));
    assert_eq!(loaded.target_id.as_deref(), Some("42"));
    assert_eq!(loaded.metadata, json!({ "version": "1.2.0" }));
    assert_eq!(loaded.ip_address, Some(ipv4));
    assert_eq!(loaded.created_at.as_second(), frozen.timestamp().as_second());
    assert_eq!(
        loaded.created_at.subsec_nanosecond() / 1_000,
        frozen.timestamp().subsec_nanosecond() / 1_000
    );

    Ok(())
}

#[laravel::test]
async fn records_system_event_without_actor_and_with_ipv6(app: Application) -> laravel::Result<()> {
    let ipv6 = IpAddr::V6(Ipv6Addr::new(0x2001, 0x0db8, 0, 0, 0, 0, 0, 1));

    let event = audit::record(AuditEntry {
        actor: None,
        action: "admin.bootstrapped",
        target_type: Some("user"),
        target_id: Some("1"),
        metadata: json!({ "source": "cli" }),
        ip_address: Some(ipv6),
    })
    .await?;

    let loaded = AuditEvent::query()
        .with(AuditEvent::actor)
        .find_or_fail(event.id)
        .await?;
    assert_eq!(loaded.actor_user_id, None);
    assert!(loaded.actor.is_none());
    assert_eq!(loaded.action, "admin.bootstrapped");
    assert_eq!(loaded.ip_address, Some(ipv6));

    let _ = app;
    Ok(())
}
