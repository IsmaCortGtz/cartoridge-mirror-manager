use laravel::prelude::*;
use laravel::view::View;

#[laravel::auth::page(two_factor_challenge)]
pub async fn show() -> View {
    view("app", ())
}
