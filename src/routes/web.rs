use laravel::auth::{Authenticate, RequirePassword};
use laravel::http::NoContent;
use laravel::http::middleware::{LimitUploads, Throttle, Timeout};
use laravel::prelude::*;

use crate::http::handlers::{admin, auth, docs, two_factor, welcome};
use crate::http::middleware::{require_active_user, require_password_changed, require_two_factor_enrolled};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/csrf-cookie", async || NoContent);
    route.get("/login", welcome::show);
    route.get("/change-password", welcome::show);
    route.get("/setup-2fa", welcome::show);
    route.get("/two-factor-challenge", welcome::two_factor_challenge);
    route.get("/admin", welcome::show);
    route.get("/admin/{*path}", welcome::show);
    route.get("/docs", docs::page_index);
    route.get("/docs/{slug}", docs::page_show);
    route.get("/api/docs", docs::api_index);
    route.get("/api/docs/{slug}", docs::api_show);

    route.prefix("/api/auth").group(|route| {
        route.post("/login", auth::login);
        route.post("/two-factor-challenge", two_factor::challenge);

        route.middleware((Authenticate, require_active_user)).group(|route| {
            route.get("/me", auth::me);
            route.post("/logout", auth::logout);
            route
                .post("/confirm-password", auth::confirm_password)
                .middleware(Throttle::per_minute(5));
            route
                .post("/password", auth::update_password)
                .middleware(Throttle::per_minute(5));

            route.get("/two-factor", two_factor::show);
            route.post("/two-factor/setup", two_factor::enable);
            route.post("/two-factor/confirm", two_factor::confirm);
            route
                .post("/two-factor/recovery-codes", two_factor::regenerate_recovery_codes)
                .middleware((require_two_factor_enrolled, RequirePassword::default()));
        });
    });

    route
        .prefix("/api/admin")
        .middleware((
            Authenticate,
            require_active_user,
            require_password_changed,
            require_two_factor_enrolled,
        ))
        .group(|route| {
            route.get("/dashboard", admin::dashboard::show);
            route.get("/audit-events", admin::audit_events::index);

            route.get("/users", admin::users::index);
            route.post("/users", admin::users::store);
            route.get("/users/{user}", admin::users::show);
            route.patch("/users/{user}", admin::users::update_user);
            route.post("/users/{user}/disable", admin::users::disable);
            route.post("/users/{user}/enable", admin::users::enable);

            route.get("/mirrors", admin::mirrors::index);
            route.post("/mirrors", admin::mirrors::store);
            route.get("/mirrors/{mirror}", admin::mirrors::show);
            route.patch("/mirrors/{mirror}", admin::mirrors::update_mirror);

            route.get("/mirrors/{mirror}/extensions", admin::extensions::index);
            route.get("/extensions/{extension}", admin::extensions::show);
            route.get("/extensions/{extension}/icon", admin::extensions::icon);
            route.patch("/extensions/{extension}", admin::extensions::update_extension);

            route.get("/extensions/{extension}/releases", admin::releases::index);
            route
                .post("/mirrors/{mirror}/releases", admin::releases::store)
                .middleware((LimitUploads::megabytes(512), Timeout::after(5.minutes())));
            route.post("/releases/{extension_release}/deprecate", admin::releases::deprecate);
            route.post(
                "/releases/{extension_release}/undeprecate",
                admin::releases::undeprecate,
            );

            route.get("/mirrors/{mirror}/signing-keys", admin::signing_keys::index);
            route.post("/mirrors/{mirror}/signing-keys", admin::signing_keys::store);
            route.patch("/signing-keys/{signing_key}", admin::signing_keys::update_key);

            route.middleware(RequirePassword::default()).group(|route| {
                route.post("/users/{user}/reset-password", admin::users::reset_password);
                route.post("/users/{user}/reset-two-factor", admin::users::reset_two_factor);
                route.delete("/users/{user}", admin::users::destroy);
                route.delete("/mirrors/{mirror}", admin::mirrors::destroy);
                route.delete("/extensions/{extension}", admin::extensions::destroy);
                route.delete("/releases/{extension_release}", admin::releases::destroy);
                route.delete("/signing-keys/{signing_key}", admin::signing_keys::destroy);
            });
        });

    route.fallback(async || laravel::abort(404));
}
