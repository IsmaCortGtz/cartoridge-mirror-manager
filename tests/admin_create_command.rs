use app::models::{AuditEvent, User, UserRole};
use laravel::testing::prelude::*;

#[laravel::test]
async fn admin_create_bootstraps_lowercase_admin_and_audits(app: Application) -> laravel::Result<()> {
    app.command("admin:create --username RootAdmin --password strong-pass-123")
        .await
        .assert_successful()
        .assert_error_output_contains("rootadmin");

    let user = User::query()
        .filter(User::username.eq("rootadmin"))
        .first()
        .await?
        .expect("admin user should be created");
    assert_eq!(user.role, UserRole::Admin);
    assert_eq!(user.display_name, "rootadmin");
    assert!(user.must_change_password);
    assert!(!user.has_two_factor());

    let event = AuditEvent::query()
        .filter(AuditEvent::action.eq("admin.bootstrapped"))
        .first()
        .await?
        .expect("bootstrap audit event should exist");
    assert_eq!(event.target_id.as_deref(), Some(user.id.to_string().as_str()));

    Ok(())
}

#[laravel::test]
async fn admin_create_rejects_duplicate_username_and_invalid_inputs(app: Application) -> laravel::Result<()> {
    User::factory()
        .admin()
        .state(|user, _| user.username("existing"))
        .create()
        .await?;

    app.command("admin:create --username existing --password strong-pass-123")
        .await
        .assert_exit_code(1);

    app.command("admin:create --username bad!name --password strong-pass-123")
        .await
        .assert_exit_code(1);

    app.command("admin:create --username shortpw --password short")
        .await
        .assert_exit_code(1);

    Ok(())
}
