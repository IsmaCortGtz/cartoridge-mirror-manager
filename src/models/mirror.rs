use laravel::auth::policy;
use laravel::model::{Faker, HasMany, IntoCreate, create, factory, model};
use laravel::prelude::Enum;
use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::models::{Extension, SigningKey, User};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Enum)]
#[serde(rename_all = "snake_case")]
pub enum MirrorAccessMode {
    Public,
    Token,
}

#[model]
pub struct Mirror {
    pub id: i64,
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub public_url: Option<String>,
    pub manifest_schema: Option<String>,
    #[default]
    pub is_default: bool,
    #[default]
    pub access_mode: MirrorAccessMode,
    #[serde(skip)]
    pub read_token_hash: Option<String>,
    #[default]
    pub read_token_header: String,
    #[default]
    pub allow_unsigned_uploads: bool,
    #[default]
    pub default_sign_uploads: bool,
    #[default]
    pub max_archive_bytes: i64,
    #[default]
    pub enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[has_many]
    pub extensions: HasMany<Extension>,
    #[has_many]
    pub signing_keys: HasMany<SigningKey>,
}

pub struct MirrorPolicy;

#[policy]
impl MirrorPolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_active()
    }

    pub fn view(user: &User, _mirror: &Mirror) -> bool {
        user.is_active()
    }

    pub fn create(user: &User) -> bool {
        user.is_active() && user.is_admin()
    }

    pub fn update(user: &User, _mirror: &Mirror) -> bool {
        user.is_active() && user.is_admin()
    }

    pub fn delete(user: &User, _mirror: &Mirror) -> bool {
        user.is_active() && user.is_admin()
    }
}

#[factory(Mirror)]
pub struct MirrorFactory;

impl MirrorFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Mirror> {
        create!(Mirror {
            slug: fake.unique().slug().to_ascii_lowercase(),
            name: fake.company(),
        })
    }

    pub fn default_mirror(self) -> Self {
        self.state(|mirror, _| mirror.is_default(true))
    }

    pub fn private_token(self, token_hash: impl Into<String>) -> Self {
        let token_hash = token_hash.into();
        self.state(move |mirror, _| {
            mirror
                .access_mode(MirrorAccessMode::Token)
                .read_token_hash(Some(token_hash.clone()))
        })
    }

    pub fn disabled(self) -> Self {
        self.state(|mirror, _| mirror.enabled(false))
    }
}
