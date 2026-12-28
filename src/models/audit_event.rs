use std::net::IpAddr;

use laravel::auth::policy;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::User;

#[model]
pub struct AuditEvent {
    pub id: i64,
    pub actor_user_id: Option<i64>,
    pub action: String,
    pub target_type: Option<String>,
    pub target_id: Option<String>,
    #[default]
    pub metadata: serde_json::Value,
    pub ip_address: Option<IpAddr>,
    pub created_at: Timestamp,

    #[belongs_to(foreign_key = "actor_user_id")]
    pub actor: BelongsTo<Option<User>>,
}

pub struct AuditEventPolicy;

#[policy]
impl AuditEventPolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_active() && user.is_admin()
    }

    pub fn view(user: &User, _event: &AuditEvent) -> bool {
        user.is_active() && user.is_admin()
    }
}

#[factory(AuditEvent)]
pub struct AuditEventFactory;

impl AuditEventFactory {
    fn definition(_fake: &mut Faker) -> impl IntoCreate<AuditEvent> {
        create!(AuditEvent {
            action: "system.event",
            created_at: laravel::now(),
        })
    }
}
