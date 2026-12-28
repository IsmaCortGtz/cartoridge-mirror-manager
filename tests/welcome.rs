use laravel::cookie::SameSite;
use laravel::testing::prelude::*;

#[laravel::test]
async fn the_app_shell_renders(app: Application) {
    app.get("/").await.assert_ok().assert_view_is("app");
}

#[laravel::test]
async fn sqlite_and_strict_session_defaults_are_active(_app: Application) {
    let config = laravel::config();

    assert_eq!(config.database.default, "sqlite");
    assert_eq!(config.session.same_site, SameSite::Strict);
    assert!(config.session.encrypt);
    assert!(config.session.http_only);
}
