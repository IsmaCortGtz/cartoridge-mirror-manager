use laravel::auth::{Authenticate, RequirePassword};
use laravel::http::NoContent;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{admin, auth, two_factor, welcome};
use crate::http::middleware::{require_active_user, require_two_factor_enrolled};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/csrf-cookie", async || NoContent);
    route.get("/two-factor-challenge", welcome::two_factor_challenge);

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
        .middleware((Authenticate, require_active_user, require_two_factor_enrolled))
        .group(|route| {
            route.get("/users", admin::users::index);
            route.post("/users", admin::users::store);
            route.get("/users/{user}", admin::users::show);
            route.patch("/users/{user}", admin::users::update_user);
            route.post("/users/{user}/disable", admin::users::disable);
            route.post("/users/{user}/enable", admin::users::enable);

            route.middleware(RequirePassword::default()).group(|route| {
                route.post("/users/{user}/reset-password", admin::users::reset_password);
                route.post("/users/{user}/reset-two-factor", admin::users::reset_two_factor);
                route.delete("/users/{user}", admin::users::destroy);
            });
        });

    route.fallback(async || laravel::abort(404));
}
