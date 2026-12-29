use app::models::{AuditEvent, User, UserRole};
use laravel::testing::prelude::*;

#[laravel::test]
async fn admin_can_manage_users_with_audit_events(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().with_two_factor().create().await?;

    // Weak password must be rejected by the 12-char strong password policy.
    app.post("/api/admin/users")
        .acting_as(&admin)
        .json(json!({
            "username": "WeakUser",
            "display_name": "Weak User",
            "role": "maintainer",
            "password": "initial-password-123"
        }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);

    let created = app
        .post("/api/admin/users")
        .acting_as(&admin)
        .json(json!({
            "username": "NewMaintainer",
            "display_name": "New Maintainer",
            "role": "maintainer",
            "password": "StrongPass!2026"
        }))
        .await;
    created
        .assert_created()
        .assert_json_path("user.username", "newmaintainer")
        .assert_json_path("user.role", "maintainer")
        .assert_json_path("user.must_change_password", true);

    let target_id = created.json()["user"]["id"].as_i64().expect("created user id");

    let list = app.get("/api/admin/users").acting_as(&admin).await;
    list.assert_ok();
    assert_eq!(list.json()["users"].as_array().map(Vec::len), Some(2));

    app.patch(format!("/api/admin/users/{target_id}"))
        .acting_as(&admin)
        .json(json!({ "display_name": "Updated Name" }))
        .await
        .assert_ok()
        .assert_json_path("user.display_name", "Updated Name");

    app.post(format!("/api/admin/users/{target_id}/disable"))
        .acting_as(&admin)
        .await
        .assert_ok();
    assert!(User::find_or_fail(target_id).await?.is_disabled());

    app.post(format!("/api/admin/users/{target_id}/enable"))
        .acting_as(&admin)
        .await
        .assert_ok();
    assert!(User::find_or_fail(target_id).await?.is_active());

    let mut target = User::find_or_fail(target_id).await?;
    let creds = laravel::auth::TwoFactorCredentials::generate()?;
    laravel::model::update!(target { two_factor: &creds }).await?;
    assert!(User::find_or_fail(target_id).await?.has_two_factor());

    app.post(format!("/api/admin/users/{target_id}/reset-two-factor"))
        .acting_as(&admin)
        .password_confirmed()
        .await
        .assert_ok()
        .assert_json_path("user.has_two_factor", false);
    assert!(!User::find_or_fail(target_id).await?.has_two_factor());

    app.delete(format!("/api/admin/users/{target_id}"))
        .acting_as(&admin)
        .password_confirmed()
        .await
        .assert_no_content();
    assert!(User::find(target_id).await?.is_none());

    assert!(
        AuditEvent::query()
            .filter(AuditEvent::action.eq("2fa.reset"))
            .exists()
            .await?
    );

    Ok(())
}

#[laravel::test]
async fn rbac_self_lockout_and_password_confirmation_are_enforced(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().with_two_factor().create().await?;
    let maintainer = User::factory().maintainer().with_two_factor().create().await?;
    let unenrolled = User::factory().admin().create().await?;

    app.get("/api/admin/users")
        .acting_as(&unenrolled)
        .await
        .assert_forbidden()
        .assert_json_path("error", "two_factor_enrollment_required");

    app.get("/api/admin/users")
        .acting_as(&maintainer)
        .await
        .assert_forbidden();

    app.post(format!("/api/admin/users/{}/disable", admin.id))
        .acting_as(&admin)
        .await
        .assert_forbidden();

    app.delete(format!("/api/admin/users/{}", admin.id))
        .acting_as(&admin)
        .password_confirmed()
        .await
        .assert_forbidden();

    app.delete(format!("/api/admin/users/{}", maintainer.id))
        .acting_as(&admin)
        .await
        .assert_status(423);

    assert_eq!(User::find_or_fail(admin.id).await?.role, UserRole::Admin);

    Ok(())
}
