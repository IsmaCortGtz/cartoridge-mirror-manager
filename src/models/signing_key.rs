use laravel::auth::policy;
use laravel::crypt::Encrypted;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Extension, Mirror, User};

#[model]
pub struct SigningKey {
    pub id: i64,
    pub mirror_id: i64,
    pub extension_id: Option<i64>,
    pub label: String,
    pub public_key: String,
    #[serde(skip)]
    pub encrypted_private_key: Option<Encrypted<String>>,
    pub fingerprint: String,
    #[default]
    pub enabled: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub mirror: BelongsTo<Mirror>,
    #[belongs_to]
    pub extension: BelongsTo<Option<Extension>>,
}

impl SigningKey {
    pub fn is_server_managed(&self) -> bool {
        self.encrypted_private_key.is_some()
    }
}

pub struct SigningKeyPolicy;

#[policy]
impl SigningKeyPolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_active()
    }

    pub fn view(user: &User, _key: &SigningKey) -> bool {
        user.is_active()
    }

    pub fn create(user: &User) -> bool {
        user.is_active() && user.is_admin()
    }

    pub fn update(user: &User, _key: &SigningKey) -> bool {
        user.is_active() && user.is_admin()
    }

    pub fn delete(user: &User, _key: &SigningKey) -> bool {
        user.is_active() && user.is_admin()
    }
}

#[factory(SigningKey)]
pub struct SigningKeyFactory;

impl SigningKeyFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<SigningKey> {
        let unique_id = fake.unique().number(1_u64..=u64::MAX);

        create!(SigningKey {
            mirror: Mirror::factory(),
            label: format!("Key {unique_id}"),
            public_key: format!("{}=", fake.alphanumeric(43)),
            fingerprint: format!("{unique_id:064x}"),
        })
    }

    pub fn server_managed(self, private_key: impl Into<String>) -> Self {
        let private_key = private_key.into();
        self.state(move |key, _| key.encrypted_private_key(Some(private_key.clone())))
    }

    pub fn disabled(self) -> Self {
        self.state(|key, _| key.enabled(false))
    }
}
