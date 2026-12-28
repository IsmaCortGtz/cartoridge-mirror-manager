use laravel::auth::{Access, Authenticatable, RememberToken, TwoFactorCredentials, policy};
use laravel::crypt::Encrypted;
use laravel::hash::PasswordHash;
use laravel::model::{Faker, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum UserRole {
    Admin,
    Maintainer,
}

#[model]
#[derive(Authenticatable)]
pub struct User {
    pub id: i64,
    #[auth(username)]
    pub username: String,
    pub display_name: String,
    #[default]
    pub role: UserRole,
    #[serde(skip)]
    pub password: PasswordHash,
    #[serde(skip)]
    pub remember_token: Option<RememberToken>,
    #[serde(skip)]
    pub two_factor: Option<Encrypted<TwoFactorCredentials>>,
    #[default]
    pub must_change_password: bool,
    pub disabled_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}

impl User {
    pub fn is_admin(&self) -> bool {
        self.role == UserRole::Admin
    }

    pub fn is_disabled(&self) -> bool {
        self.disabled_at.is_some()
    }

    pub fn is_active(&self) -> bool {
        self.disabled_at.is_none()
    }
}

pub struct UserPolicy;

#[policy]
impl UserPolicy {
    pub fn view_any(actor: &User) -> bool {
        actor.is_active() && actor.is_admin()
    }

    pub fn view(actor: &User, target: &User) -> bool {
        actor.is_active() && (actor.is_admin() || actor.id == target.id)
    }

    pub fn create(actor: &User) -> bool {
        actor.is_active() && actor.is_admin()
    }

    pub fn update(actor: &User, _target: &User) -> bool {
        actor.is_active() && actor.is_admin()
    }

    pub fn disable(actor: &User, target: &User) -> Access {
        if !actor.is_active() || !actor.is_admin() {
            return Access::deny("This action is unauthorized.");
        }
        if actor.id == target.id {
            return Access::deny("Administrators cannot disable their own account.");
        }
        Access::allow()
    }

    pub fn delete(actor: &User, target: &User) -> Access {
        if !actor.is_active() || !actor.is_admin() {
            return Access::deny("This action is unauthorized.");
        }
        if actor.id == target.id {
            return Access::deny("Administrators cannot delete their own account.");
        }
        Access::allow()
    }

    pub fn reset_two_factor(actor: &User, _target: &User) -> bool {
        actor.is_active() && actor.is_admin()
    }
}

#[factory(User)]
pub struct UserFactory;

impl UserFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<User> {
        create!(User {
            username: fake.unique().user_name().to_ascii_lowercase(),
            display_name: fake.name(),
            password: "password",
        })
    }

    pub fn admin(self) -> Self {
        self.state(|user, _| user.role(UserRole::Admin))
    }

    pub fn maintainer(self) -> Self {
        self.state(|user, _| user.role(UserRole::Maintainer))
    }

    pub fn disabled(self) -> Self {
        self.state(|user, _| user.disabled_at(laravel::now()))
    }

    pub fn must_change_password(self) -> Self {
        self.state(|user, _| user.must_change_password(true))
    }

    pub fn with_two_factor(self) -> Self {
        let credentials = TwoFactorCredentials::generate().expect("two-factor credentials generation failed");
        self.state(move |user, _| user.two_factor(&credentials))
    }
}
