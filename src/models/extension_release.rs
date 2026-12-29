use laravel::auth::policy;
use laravel::db::Json;
use laravel::model::{BelongsTo, Faker, IntoCreate, create, factory, model};
use laravel::time::Timestamp;

use crate::models::{Extension, User};

#[model]
pub struct ExtensionRelease {
    pub id: i64,
    pub extension_id: i64,
    pub version: String,
    pub archive_path: String,
    pub sha256: String,
    pub size: i64,
    pub required_library_version: String,
    pub required_app_version: String,
    #[default]
    pub platforms: Json<Vec<String>>,
    #[default]
    pub permissions: Json<Vec<String>>,
    #[default]
    pub signed: bool,
    pub signer_fingerprint: Option<String>,
    pub changelog: Option<String>,
    #[default]
    pub deprecated: bool,
    #[default]
    pub downloads_count: i64,
    pub published_at: Option<Timestamp>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,

    #[belongs_to]
    pub extension: BelongsTo<Extension>,
}

pub struct ExtensionReleasePolicy;

#[policy]
impl ExtensionReleasePolicy {
    pub fn view_any(user: &User) -> bool {
        user.is_active()
    }

    pub fn view(user: &User, _release: &ExtensionRelease) -> bool {
        user.is_active()
    }

    pub fn create(user: &User) -> bool {
        user.is_active()
    }

    pub fn update(user: &User, _release: &ExtensionRelease) -> bool {
        user.is_active()
    }

    pub fn delete(user: &User, _release: &ExtensionRelease) -> bool {
        user.is_active() && user.is_admin()
    }
}

#[factory(ExtensionRelease)]
pub struct ExtensionReleaseFactory;

impl ExtensionReleaseFactory {
    fn definition(fake: &mut Faker) -> impl IntoCreate<ExtensionRelease> {
        let patch = fake.unique().number(1_u32..=99_999);
        let version = format!("1.0.{patch}");

        create!(ExtensionRelease {
            extension: Extension::factory(),
            version: version.clone(),
            archive_path: format!("mirrors/default/extensions/sample/releases/{version}.zip"),
            sha256: format!("{:064x}", u64::from(patch)),
            size: 4096,
            required_library_version: ">=0.2.0",
            required_app_version: ">=1.0.0",
        })
    }

    pub fn signed(self, fingerprint: impl Into<String>) -> Self {
        let fingerprint = fingerprint.into();
        self.state(move |release, _| release.signed(true).signer_fingerprint(Some(fingerprint.clone())))
    }

    pub fn deprecated(self) -> Self {
        self.state(|release, _| release.deprecated(true))
    }

    pub fn published(self) -> Self {
        self.state(|release, _| release.published_at(laravel::now()))
    }
}
