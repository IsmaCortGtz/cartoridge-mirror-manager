use laravel::config::session::Session;
use laravel::config::{self, Env};
use laravel::cookie::SameSite;

#[config::section]
fn session(env: &Env) -> Session {
    let mut session = Session::from_env(env);

    if env.get::<String>("SESSION_SAME_SITE").is_none() {
        session.same_site = SameSite::Strict;
    }
    if env.get::<bool>("SESSION_ENCRYPT").is_none() {
        session.encrypt = true;
    }
    session.http_only = env.get("SESSION_HTTP_ONLY").unwrap_or(true);

    session
}
