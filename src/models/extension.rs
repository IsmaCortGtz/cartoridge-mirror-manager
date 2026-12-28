use laravel::auth::policy;
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, HasMany, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{ExtensionRelease, Mirror, SigningKey, User};

#[model]
pub struct Extension {
    pub id: i64,
    pub mirror_id: i64,
    pub extension_id: String,
    pub name: String,
    pub author: String,
    pub description: Option<String>,
    pub license: Option<String>,
    #[default]
    pub keywords: Json<Vec<String>>,
    pub cover_path: Option<String>,
    pub icon_path: Option<String>,
    #[default]
    pub metadata: serde_json::Value,
    #[default]
    pub published: bool,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub mirror: BelongsTo<Mirror>,
    #[has_many]
    pub releases: HasMany<ExtensionRelease>,
    #[has_many]
    pub signing_keys: HasMany<SigningKey>,
}

pub struct ExtensionPolicy;

#[policy]
impl ExtensionPolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_active()
    }

    pub fn view(user: &User, _extension: &Extension) -> bool {
        user.is_active()
    }

    pub fn create(user: &User) -> bool {
        user.is_active()
    }

    pub fn update(user: &User, _extension: &Extension) -> bool {
        user.is_active()
    }

    pub fn delete(user: &User, _extension: &Extension) -> bool {
        user.is_active() && user.is_admin()
    }
}

#[factory(Extension)]
pub struct ExtensionFactory;

impl ExtensionFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<Extension> {
        create!(Extension {
            mirror: Mirror::factory(),
            extension_id: format!("org.cartoridge.{}", fake.unique().slug()),
            name: fake.words(2),
            author: fake.name(),
        })
    }

    pub fn unpublished(self) -> Self {
        self.state(|extension, _| extension.published(false))
    }
}
