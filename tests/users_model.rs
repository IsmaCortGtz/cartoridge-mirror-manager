use app::models::{User, UserPolicy, UserRole};
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_default_to_maintainer_without_two_factor(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    assert_eq!(user.role, UserRole::Maintainer);
    assert!(user.is_active());
    assert!(!user.is_admin());
    assert!(!user.is_disabled());
    assert!(!user.must_change_password);
    assert!(!user.has_two_factor());
    assert_eq!(user.username, user.username.to_ascii_lowercase());

    let _ = app;
    Ok(())
}

#[laravel::test]
async fn user_json_omits_secrets_and_has_no_email_or_phone(app: Application) -> laravel::Result<()> {
    let user = User::factory().admin().with_two_factor().create().await?;
    assert!(user.has_two_factor());

    let json = serde_json::to_value(&user)?;
    let obj = json.as_object().expect("serialized user should be an object");

    assert!(obj.contains_key("username"));
    assert!(obj.contains_key("display_name"));
    assert!(obj.contains_key("role"));
    assert!(!obj.contains_key("password"));
    assert!(!obj.contains_key("remember_token"));
    assert!(!obj.contains_key("two_factor"));
    assert!(!obj.contains_key("email"));
    assert!(!obj.contains_key("email_verified_at"));
    assert!(!obj.contains_key("phone"));

    let _ = app;
    Ok(())
}

#[laravel::test]
async fn user_policy_enforces_role_and_self_lockout_guards(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let other_admin = User::factory().admin().create().await?;
    let maintainer = User::factory().maintainer().create().await?;
    let disabled_admin = User::factory().admin().disabled().create().await?;

    assert!(admin.can(UserPolicy::view_any, ()).await?);
    assert!(admin.can(UserPolicy::create, ()).await?);
    assert!(admin.can(UserPolicy::view, &maintainer).await?);
    assert!(admin.can(UserPolicy::update, &maintainer).await?);
    assert!(admin.can(UserPolicy::disable, &maintainer).await?);
    assert!(admin.can(UserPolicy::delete, &other_admin).await?);
    assert!(admin.can(UserPolicy::reset_two_factor, &maintainer).await?);

    assert!(!admin.can(UserPolicy::disable, &admin).await?);
    assert!(!admin.can(UserPolicy::delete, &admin).await?);

    assert!(maintainer.can(UserPolicy::view, &maintainer).await?);
    assert!(!maintainer.can(UserPolicy::view, &admin).await?);
    assert!(!maintainer.can(UserPolicy::view_any, ()).await?);
    assert!(!maintainer.can(UserPolicy::create, ()).await?);
    assert!(!maintainer.can(UserPolicy::update, &maintainer).await?);
    assert!(!maintainer.can(UserPolicy::disable, &other_admin).await?);
    assert!(!maintainer.can(UserPolicy::delete, &other_admin).await?);

    assert!(!disabled_admin.can(UserPolicy::view_any, ()).await?);
    assert!(!disabled_admin.can(UserPolicy::view, &disabled_admin).await?);
    assert!(!disabled_admin.can(UserPolicy::create, ()).await?);
    assert!(!disabled_admin.can(UserPolicy::disable, &maintainer).await?);
    assert!(!disabled_admin.can(UserPolicy::delete, &maintainer).await?);

    let _ = app;
    Ok(())
}
