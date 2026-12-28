use app::models::User;
use laravel::testing::prelude::*;

#[laravel::test]
async fn csrf_cookie_endpoint_returns_no_content(app: Application) {
    app.get("/csrf-cookie").await.assert_no_content();
}

#[laravel::test]
async fn login_me_and_logout_manage_cookie_session(app: Application) -> laravel::Result<()> {
    let user = User::factory()
        .admin()
        .state(|u, _| u.username("operator"))
        .create()
        .await?;

    let login = app
        .post("/api/auth/login")
        .json(json!({ "username": "Operator", "password": "password" }))
        .await;
    login
        .assert_ok()
        .assert_json_path("two_factor", false)
        .assert_json_path("user.username", "operator")
        .assert_json_path("user.requires_two_factor_setup", true);

    app.get("/api/auth/me")
        .with_cookies_from(&login)
        .await
        .assert_ok()
        .assert_json_path("user.id", user.id);

    let logout = app.post("/api/auth/logout").with_cookies_from(&login).await;
    logout.assert_no_content();

    app.get("/api/auth/me")
        .with_cookies_from(&logout)
        .await
        .assert_unauthorized();

    Ok(())
}

#[laravel::test]
async fn invalid_password_and_disabled_user_are_rejected(app: Application) -> laravel::Result<()> {
    let _active = User::factory().state(|u, _| u.username("alice")).create().await?;
    let _disabled = User::factory()
        .disabled()
        .state(|u, _| u.username("bob"))
        .create()
        .await?;

    app.post("/api/auth/login")
        .json(json!({ "username": "alice", "password": "wrong-password" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["username"]);

    app.post("/api/auth/login")
        .json(json!({ "username": "bob", "password": "password" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["username"]);

    Ok(())
}

#[laravel::test]
async fn confirm_password_validates_current_password(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/auth/confirm-password")
        .acting_as(&user)
        .json(json!({ "password": "password" }))
        .await
        .assert_no_content();

    app.post("/api/auth/confirm-password")
        .acting_as(&user)
        .json(json!({ "password": "incorrect" }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["password"]);

    Ok(())
}
