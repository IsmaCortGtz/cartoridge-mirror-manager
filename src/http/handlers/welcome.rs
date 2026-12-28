use laravel::prelude::*;
use laravel::view::View;

pub async fn show() -> View {
    view("app", ())
}

#[laravel::auth::page(two_factor_challenge)]
pub async fn two_factor_challenge() -> View {
    view("app", ())
}
