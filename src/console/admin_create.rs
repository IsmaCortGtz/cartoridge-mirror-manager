use laravel::console::{Console, command};
use laravel::model::create;
use serde_json::json;

use crate::actions::audit::{self, AuditEntry};
use crate::models::{User, UserRole};

/// Create an administrator account from the command line.
#[command("admin:create")]
pub async fn admin_create(
    /// Username for the new administrator account.
    #[arg(long)]
    username: String,
    /// Password for the new administrator account (minimum 8 characters).
    #[arg(long)]
    password: String,
    /// Optional display name (defaults to the username).
    #[arg(long)]
    display_name: Option<String>,
    console: &mut Console,
) -> laravel::Result<u8> {
    let username = username.trim().to_ascii_lowercase();

    if !is_valid_username(&username) {
        console.error("Username must be 3-64 characters and contain only a-z, 0-9, '.', '_', or '-'.");
        return Ok(1);
    }

    if password.len() < 8 {
        console.error("Password must be at least 8 characters long.");
        return Ok(1);
    }

    if User::query().filter(User::username.eq(&username)).exists().await? {
        console.error(format!("User `{username}` already exists."));
        return Ok(1);
    }

    let display_name = display_name
        .map(|name| name.trim().to_owned())
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| username.clone());

    let user = create!(User {
        username: &username,
        display_name: &display_name,
        role: UserRole::Admin,
        password: &password,
        must_change_password: true,
    })
    .await?;

    let target_id = user.id.to_string();
    audit::record(AuditEntry {
        actor: None,
        action: "admin.bootstrapped",
        target_type: Some("user"),
        target_id: Some(&target_id),
        metadata: json!({ "username": &user.username, "source": "cli" }),
        ip_address: None,
    })
    .await?;

    console.success(format!("Admin user `{}` created.", user.username));

    Ok(0)
}

fn is_valid_username(username: &str) -> bool {
    (3..=64).contains(&username.len())
        && username
            .bytes()
            .all(|byte| byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-'))
}
