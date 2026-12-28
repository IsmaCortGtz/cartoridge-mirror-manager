use app::models::{
    AuditEvent, AuditEventPolicy, Extension, ExtensionPolicy, ExtensionRelease, ExtensionReleasePolicy, Mirror,
    MirrorAccessMode, MirrorPolicy, SigningKey, SigningKeyPolicy, User,
};
use laravel::db;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn domain_models_eager_load_relationships(app: Application) -> laravel::Result<()> {
    let user = User::factory().admin().create().await?;
    let mirror = Mirror::factory().default_mirror().create().await?;
    let extension = Extension::factory().for_(Extension::mirror, &mirror).create().await?;
    let _release = ExtensionRelease::factory()
        .for_(ExtensionRelease::extension, &extension)
        .published()
        .create()
        .await?;
    let _key = SigningKey::factory().for_(SigningKey::mirror, &mirror).create().await?;
    let _event = AuditEvent::factory().for_(AuditEvent::actor, &user).create().await?;

    let loaded_mirror = Mirror::query()
        .with((Mirror::extensions, Mirror::signing_keys))
        .find_or_fail(mirror.id)
        .await?;
    assert_eq!(loaded_mirror.extensions.len(), 1);
    assert_eq!(loaded_mirror.signing_keys.len(), 1);
    assert!(loaded_mirror.is_default);
    assert_eq!(loaded_mirror.access_mode, MirrorAccessMode::Public);

    let loaded_extension = Extension::query()
        .with((Extension::mirror, Extension::releases))
        .find_or_fail(extension.id)
        .await?;
    assert_eq!(loaded_extension.mirror.id, mirror.id);
    assert_eq!(loaded_extension.releases.len(), 1);

    let loaded_event = AuditEvent::query()
        .with(AuditEvent::actor)
        .first()
        .await?
        .expect("audit event should exist");
    assert_eq!(loaded_event.actor.as_ref().map(|actor| actor.id), Some(user.id));

    let _ = app;
    Ok(())
}

#[laravel::test]
async fn secrets_are_encrypted_at_rest_and_hidden_in_json(app: Application) -> laravel::Result<()> {
    let mirror = Mirror::factory().private_token("hashed-read-token").create().await?;
    let mirror_json = serde_json::to_value(&mirror)?;
    assert!(
        !mirror_json
            .as_object()
            .expect("mirror json object")
            .contains_key("read_token_hash")
    );

    let secret = "secret-ed25519-key";
    let key = SigningKey::factory()
        .for_(SigningKey::mirror, &mirror)
        .server_managed(secret)
        .create()
        .await?;
    assert!(key.is_server_managed());

    let loaded = SigningKey::find_or_fail(key.id).await?;
    assert_eq!(
        loaded.encrypted_private_key.as_deref().map(String::as_str),
        Some(secret)
    );

    let key_id = key.id;
    let raw_row = db::query!("SELECT encrypted_private_key FROM signing_keys WHERE id = {key_id}")
        .select_one()
        .await?
        .expect("signing key row should exist");
    let raw_ciphertext: String = raw_row.try_get("encrypted_private_key")?;
    assert_ne!(raw_ciphertext, secret);
    assert!(!raw_ciphertext.contains(secret));

    let key_json = serde_json::to_value(&loaded)?;
    assert!(
        !key_json
            .as_object()
            .expect("key json object")
            .contains_key("encrypted_private_key")
    );

    let _ = app;
    Ok(())
}

#[laravel::test]
async fn domain_unique_constraints_are_enforced(app: Application) -> laravel::Result<()> {
    let mirror = Mirror::factory().create().await?;
    let dup_mirror = create!(Mirror::factory() { slug: &mirror.slug }).await;
    assert!(dup_mirror.is_err());

    let extension = Extension::factory().for_(Extension::mirror, &mirror).create().await?;
    let dup_extension = create!(Extension::factory() {
        mirror: &mirror,
        extension_id: &extension.extension_id,
    })
    .await;
    assert!(dup_extension.is_err());

    let release = ExtensionRelease::factory()
        .for_(ExtensionRelease::extension, &extension)
        .create()
        .await?;
    let dup_release = create!(ExtensionRelease::factory() {
        extension: &extension,
        version: &release.version,
    })
    .await;
    assert!(dup_release.is_err());

    let key = SigningKey::factory().for_(SigningKey::mirror, &mirror).create().await?;
    let dup_key = create!(SigningKey::factory() {
        mirror: &mirror,
        fingerprint: &key.fingerprint,
    })
    .await;
    assert!(dup_key.is_err());

    let _ = app;
    Ok(())
}

#[laravel::test]
async fn domain_policies_enforce_role_boundaries(app: Application) -> laravel::Result<()> {
    let admin = User::factory().admin().create().await?;
    let maintainer = User::factory().maintainer().create().await?;
    let disabled_admin = User::factory().admin().disabled().create().await?;

    let mirror = Mirror::factory().create().await?;
    let extension = Extension::factory().for_(Extension::mirror, &mirror).create().await?;
    let release = ExtensionRelease::factory()
        .for_(ExtensionRelease::extension, &extension)
        .create()
        .await?;
    let key = SigningKey::factory().for_(SigningKey::mirror, &mirror).create().await?;
    let event = AuditEvent::factory().for_(AuditEvent::actor, &admin).create().await?;

    assert!(admin.can(MirrorPolicy::create, ()).await?);
    assert!(admin.can(MirrorPolicy::update, &mirror).await?);
    assert!(admin.can(MirrorPolicy::delete, &mirror).await?);
    assert!(admin.can(ExtensionPolicy::delete, &extension).await?);
    assert!(admin.can(ExtensionReleasePolicy::delete, &release).await?);
    assert!(admin.can(SigningKeyPolicy::create, ()).await?);
    assert!(admin.can(SigningKeyPolicy::delete, &key).await?);
    assert!(admin.can(AuditEventPolicy::view_any, ()).await?);
    assert!(admin.can(AuditEventPolicy::view, &event).await?);

    assert!(maintainer.can(MirrorPolicy::view_any, ()).await?);
    assert!(maintainer.can(MirrorPolicy::view, &mirror).await?);
    assert!(!maintainer.can(MirrorPolicy::create, ()).await?);
    assert!(!maintainer.can(MirrorPolicy::update, &mirror).await?);
    assert!(!maintainer.can(MirrorPolicy::delete, &mirror).await?);
    assert!(maintainer.can(ExtensionPolicy::create, ()).await?);
    assert!(maintainer.can(ExtensionPolicy::update, &extension).await?);
    assert!(!maintainer.can(ExtensionPolicy::delete, &extension).await?);
    assert!(maintainer.can(ExtensionReleasePolicy::create, ()).await?);
    assert!(maintainer.can(ExtensionReleasePolicy::update, &release).await?);
    assert!(!maintainer.can(ExtensionReleasePolicy::delete, &release).await?);
    assert!(maintainer.can(SigningKeyPolicy::view_any, ()).await?);
    assert!(!maintainer.can(SigningKeyPolicy::create, ()).await?);
    assert!(!maintainer.can(SigningKeyPolicy::delete, &key).await?);
    assert!(!maintainer.can(AuditEventPolicy::view_any, ()).await?);
    assert!(!maintainer.can(AuditEventPolicy::view, &event).await?);

    assert!(!disabled_admin.can(MirrorPolicy::view_any, ()).await?);
    assert!(!disabled_admin.can(ExtensionPolicy::create, ()).await?);
    assert!(!disabled_admin.can(ExtensionReleasePolicy::update, &release).await?);
    assert!(!disabled_admin.can(SigningKeyPolicy::view, &key).await?);
    assert!(!disabled_admin.can(AuditEventPolicy::view_any, ()).await?);

    let _ = app;
    Ok(())
}
