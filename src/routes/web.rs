use laravel::auth::Authenticate;
use laravel::http::NoContent;
use laravel::http::middleware::Throttle;
use laravel::prelude::*;

use crate::http::handlers::{auth, welcome};

pub fn routes(route: &mut Router) {
    route.get("/", welcome::show);
    route.get("/csrf-cookie", async || NoContent);
    route.get("/two-factor-challenge", welcome::two_factor_challenge);

    route.prefix("/api/auth").group(|route| {
        route.post("/login", auth::login);

        route.middleware(Authenticate).group(|route| {
            route.get("/me", auth::me);
            route.post("/logout", auth::logout);
            route
                .post("/confirm-password", auth::confirm_password)
                .middleware(Throttle::per_minute(5));
            route
                .post("/password", auth::update_password)
                .middleware(Throttle::per_minute(5));
        });
    });

    route.fallback(async || laravel::abort(404));
}
