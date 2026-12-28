use app::models::User;
use laravel::auth::TwoFactorCredentials;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn users_can_enroll_in_totp_and_receive_recovery_codes(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    let setup = app.post("/api/auth/two-factor/setup").acting_as(&user).await;
    setup.assert_ok();
    let setup_json = setup.json();
    assert!(setup_json["key"].as_str().is_some_and(|key| !key.is_empty()));
    assert!(setup_json["qrCode"].as_str().unwrap_or_default().contains("<svg"));

    let confirm = app
        .post("/api/auth/two-factor/confirm")
        .acting_as(&user)
        .with_cookies_from(&setup)
        .json(json!({ "code": setup.two_factor_code() }))
        .await;
    confirm.assert_ok().assert_json_path("enabled", true);
    let confirm_json = confirm.json();
    let codes = confirm_json["recoveryCodes"]
        .as_array()
        .expect("recoveryCodes should be an array");
    assert_eq!(codes.len(), 8);

    assert!(User::find_or_fail(user.id).await?.has_two_factor());

    Ok(())
}

#[laravel::test]
async fn enrolled_user_must_pass_two_factor_challenge_and_recovery_code_burns_once(
    app: Application,
) -> laravel::Result<()> {
    let credentials = TwoFactorCredentials::generate()?;
    let recovery_code = credentials.recovery_codes()[0].clone();

    let user = create!(User::factory() {
        username: "secured_user",
        password: "password",
        two_factor: &credentials,
    })
    .await?;

    let login = app
        .post("/api/auth/login")
        .json(json!({ "username": "secured_user", "password": "password" }))
        .await;
    login.assert_ok().assert_json_path("two_factor", true).assert_guest();

    app.post("/api/auth/two-factor-challenge")
        .with_cookies_from(&login)
        .json(json!({ "code": credentials.current_code() }))
        .await
        .assert_ok()
        .assert_authenticated_as(&user);

    // Log in again and use a recovery code once; second reuse must fail.
    let login_recovery = app
        .post("/api/auth/login")
        .json(json!({ "username": "secured_user", "password": "password" }))
        .await;
    login_recovery.assert_ok().assert_json_path("two_factor", true);

    app.post("/api/auth/two-factor-challenge")
        .with_cookies_from(&login_recovery)
        .json(json!({ "code": recovery_code }))
        .await
        .assert_ok()
        .assert_authenticated_as(&user);

    let login_reuse = app
        .post("/api/auth/login")
        .json(json!({ "username": "secured_user", "password": "password" }))
        .await;
    login_reuse.assert_ok().assert_json_path("two_factor", true);

    app.post("/api/auth/two-factor-challenge")
        .with_cookies_from(&login_reuse)
        .json(json!({ "code": recovery_code }))
        .await
        .assert_unprocessable()
        .assert_invalid(&["code"]);

    Ok(())
}

#[laravel::test]
async fn unenrolled_user_is_blocked_from_recovery_regeneration(app: Application) -> laravel::Result<()> {
    let user = User::factory().create().await?;

    app.post("/api/auth/two-factor/recovery-codes")
        .acting_as(&user)
        .password_confirmed()
        .await
        .assert_forbidden()
        .assert_json_path("error", "two_factor_enrollment_required");

    Ok(())
}
