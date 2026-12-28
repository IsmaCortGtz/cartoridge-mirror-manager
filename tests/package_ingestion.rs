use std::io::{Cursor, Write};
use std::path::Path;

use app::actions::packages::{IngestError, IngestOptions, PackageLimits, ingest_release, inspect_zip, signing};
use app::models::{Mirror, SigningKey, User};
use app::support::mirror_storage::MIRROR_DISK;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;
use sha2::{Digest, Sha256};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

fn build_cartoridge_zip(
    extension_id: &str,
    version: &str,
    sign_with: Option<&str>,
    tamper_asset_hash: bool,
    orphan_entry: Option<&str>,
) -> Vec<u8> {
    let cover_bytes = b"fake-webp-cover-bytes";
    let cover_hash = if tamper_asset_hash {
        "0".repeat(64)
    } else {
        sha256_hex(cover_bytes)
    };

    let manifest = json!({
        "manifestVersion": 1,
        "id": extension_id,
        "name": "Test Realm",
        "version": version,
        "author": "CartoRidge QA",
        "requiredLibraryVersion": ">=0.2.0",
        "requiredAppVersion": ">=1.0.0",
        "description": "Synthetic test extension",
        "license": "GPL-3.0-only",
        "keywords": ["test", "map"],
        "icon": "assets/cover.webp",
        "permissions": ["progress.read"],
        "assets": [
            {
                "path": "assets/cover.webp",
                "sha256": cover_hash,
                "size": cover_bytes.len(),
                "mimeType": "image/webp"
            }
        ],
        "functions": [],
        "metadata": {
            "cartoridge": {
                "apiVersion": "1.0",
                "game": {
                    "titleKey": "game.title",
                    "coverAsset": "assets/cover.webp"
                },
                "i18n": {
                    "defaultLocale": "en",
                    "supportedLocales": ["en", "es"]
                },
                "dataSource": {
                    "type": "json",
                    "path": "assets/cover.webp"
                },
                "layers": [
                    {
                        "id": "surface",
                        "nameKey": "layers.surface",
                        "order": 1,
                        "defaultVisible": true,
                        "tileSource": { "type": "image", "path": "assets/cover.webp" },
                        "tileSize": 256,
                        "minZoom": 0,
                        "maxZoom": 2,
                        "bounds": [0, 0, 1024, 1024],
                        "crs": "cartesian"
                    }
                ],
                "categories": [
                    {
                        "id": "landmark",
                        "nameKey": "categories.landmark",
                        "iconAsset": "assets/cover.webp",
                        "defaultVisible": true,
                        "trackable": true
                    }
                ]
            }
        }
    });

    let manifest_bytes = serde_json::to_vec(&manifest).expect("manifest JSON");
    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut cursor);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);

        writer.start_file("manifest.json", opts).unwrap();
        writer.write_all(&manifest_bytes).unwrap();

        writer.start_file("assets/cover.webp", opts).unwrap();
        writer.write_all(cover_bytes).unwrap();

        if let Some(orphan) = orphan_entry {
            writer.start_file(orphan, opts).unwrap();
            writer.write_all(b"evil").unwrap();
        }

        if let Some(private_key) = sign_with {
            let (sig_bytes, _) = signing::sign_manifest_bytes(&manifest_bytes, private_key).unwrap();
            writer.start_file("manifest.sig", opts).unwrap();
            writer.write_all(&sig_bytes).unwrap();
        }

        writer.finish().unwrap();
    }
    cursor.into_inner()
}

#[laravel::test]
fn inspect_zip_accepts_unsigned_and_signed_packages() -> laravel::Result<()> {
    let unsigned = build_cartoridge_zip("org.cartoridge.test", "1.0.0", None, false, None);
    let inspected = inspect_zip(&unsigned, &PackageLimits::default()).expect("unsigned zip should pass");
    assert_eq!(inspected.id, "org.cartoridge.test");
    assert_eq!(inspected.version, "1.0.0");
    assert!(inspected.signature.is_none());
    assert!(inspected.extracted_cover.is_some());

    let kp = signing::generate_keypair();
    let signed = build_cartoridge_zip(
        "org.cartoridge.test",
        "1.0.1",
        Some(&kp.private_key_base64),
        false,
        None,
    );
    let inspected_signed = inspect_zip(&signed, &PackageLimits::default()).expect("signed zip should pass");
    assert_eq!(
        inspected_signed.signature.as_ref().map(|sig| sig.fingerprint.as_str()),
        Some(kp.fingerprint.as_str())
    );

    Ok(())
}

#[laravel::test]
fn inspect_zip_verifies_real_cartoridge_sample_realm_fixture() {
    let fixture_path = Path::new("../CartoRidge/fixtures/sample-realm/dist/sample-realm.zip");
    if !fixture_path.exists() {
        return;
    }

    let bytes = std::fs::read(fixture_path).expect("read sample-realm.zip");
    let inspected = inspect_zip(&bytes, &PackageLimits::default()).expect("sample-realm.zip should pass inspection");
    assert_eq!(inspected.id, "com.cartoridge.sample-realm");
    assert!(inspected.signature.is_some());
}

#[laravel::test]
fn inspect_zip_rejects_corrupted_traversal_orphan_and_hash_mismatch() {
    assert!(inspect_zip(b"not-a-zip", &PackageLimits::default()).is_err());

    let traversal = build_cartoridge_zip("org.cartoridge.bad", "1.0.0", None, false, Some("../evil.txt"));
    assert!(inspect_zip(&traversal, &PackageLimits::default()).is_err());

    let orphan = build_cartoridge_zip("org.cartoridge.bad", "1.0.0", None, false, Some("extra.bin"));
    assert!(inspect_zip(&orphan, &PackageLimits::default()).is_err());

    let bad_hash = build_cartoridge_zip("org.cartoridge.bad", "1.0.0", None, true, None);
    assert!(inspect_zip(&bad_hash, &PackageLimits::default()).is_err());
}

#[laravel::test]
async fn ingest_release_enforces_unsigned_policy_and_auto_signs(app: Application) -> laravel::Result<()> {
    let fake_disk = storage::fake(MIRROR_DISK)?;
    let admin = User::factory().admin().with_two_factor().create().await?;
    let strict_mirror = Mirror::factory()
        .state(|m, _| m.allow_unsigned_uploads(false).default_sign_uploads(false))
        .create()
        .await?;

    let unsigned = build_cartoridge_zip("org.cartoridge.auto", "1.0.0", None, false, None);

    let rejected = ingest_release(IngestOptions {
        mirror: &strict_mirror,
        actor: &admin,
        zip_bytes: unsigned.clone(),
        changelog: None,
        sign_if_unsigned: false,
        ip_address: None,
    })
    .await;
    assert!(matches!(rejected, Err(IngestError::UnsignedNotAllowed)));

    let ingested = ingest_release(IngestOptions {
        mirror: &strict_mirror,
        actor: &admin,
        zip_bytes: unsigned.clone(),
        changelog: Some("Initial signed release".to_owned()),
        sign_if_unsigned: true,
        ip_address: None,
    })
    .await
    .expect("auto-signed release should succeed");

    assert!(ingested.release.signed);
    assert!(ingested.generated_key.is_some());
    fake_disk.assert_exists(&ingested.release.archive_path).await;

    let stored_bytes = app::support::mirror_storage::disk()?
        .get(&ingested.release.archive_path)
        .await?;
    let re_inspected = inspect_zip(&stored_bytes, &PackageLimits::default()).expect("stored signed zip valid");
    assert!(re_inspected.signature.is_some());

    let key = SigningKey::find_or_fail(ingested.generated_key.unwrap().id).await?;
    assert!(key.is_server_managed());

    let duplicate = ingest_release(IngestOptions {
        mirror: &strict_mirror,
        actor: &admin,
        zip_bytes: unsigned,
        changelog: None,
        sign_if_unsigned: true,
        ip_address: None,
    })
    .await;
    assert!(matches!(duplicate, Err(IngestError::DuplicateVersion(_))));

    let _ = app;
    Ok(())
}
