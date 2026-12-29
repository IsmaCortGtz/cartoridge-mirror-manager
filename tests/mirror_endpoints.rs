use std::collections::BTreeSet;
use std::io::{Cursor, Write};

use app::actions::packages::{IngestOptions, ingest_release};
use app::models::{Mirror, User};
use app::support::mirror_storage::MIRROR_DISK;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::{Value, json};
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

fn minimal_zip(id: &str, version: &str) -> Vec<u8> {
    let cover_bytes = b"webp-cover-bytes";
    let manifest = json!({
        "manifestVersion": 1,
        "id": id,
        "name": "Contract Realm",
        "version": version,
        "author": "CartoRidge QA",
        "requiredLibraryVersion": ">=0.2.0",
        "requiredAppVersion": ">=1.0.0",
        "icon": "assets/cover.webp",
        "permissions": ["progress.read"],
        "assets": [
            {
                "path": "assets/cover.webp",
                "sha256": sha256_hex(cover_bytes),
                "size": cover_bytes.len(),
                "mimeType": "image/webp"
            }
        ],
        "functions": [],
        "metadata": {
            "cartoridge": {
                "apiVersion": "1.0",
                "game": { "titleKey": "game.title", "coverAsset": "assets/cover.webp" },
                "i18n": { "defaultLocale": "en", "supportedLocales": ["en", "es"] },
                "dataSource": { "type": "json", "path": "assets/cover.webp" },
                "layers": [{ "id": "surface" }, { "id": "sky" }],
                "categories": [{ "id": "pin" }]
            }
        }
    });

    let mut cursor = Cursor::new(Vec::new());
    {
        let mut writer = ZipWriter::new(&mut cursor);
        let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        writer.start_file("manifest.json", opts).unwrap();
        writer.write_all(&serde_json::to_vec(&manifest).unwrap()).unwrap();
        writer.start_file("assets/cover.webp", opts).unwrap();
        writer.write_all(cover_bytes).unwrap();
        writer.finish().unwrap();
    }
    cursor.into_inner()
}

fn assert_only_allowed_keys(obj: &Value, allowed: &[&str], label: &str) {
    let map = obj.as_object().unwrap_or_else(|| panic!("{label} must be an object"));
    let allowed_set: BTreeSet<&str> = allowed.iter().copied().collect();
    for key in map.keys() {
        assert!(allowed_set.contains(key.as_str()), "unexpected key '{key}' in {label}");
    }
}

#[laravel::test]
async fn mirror_index_matches_strict_rnx_contract_and_serves_assets(app: Application) -> laravel::Result<()> {
    let _fake_disk = storage::fake(MIRROR_DISK)?;
    let admin = User::factory().admin().with_two_factor().create().await?;
    let mirror = Mirror::factory()
        .default_mirror()
        .state(|m, _| {
            m.slug("official")
                .name("Official Mirror")
                .public_url(Some("https://mirror.example.com".to_owned()))
        })
        .create()
        .await?;

    let v1 = ingest_release(IngestOptions {
        mirror: &mirror,
        actor: &admin,
        zip_bytes: minimal_zip("org.cartoridge.contract", "1.0.0"),
        changelog: Some("v1".to_owned()),
        sign_if_unsigned: true,
        ip_address: None,
    })
    .await
    .expect("ingest v1");

    let v2 = ingest_release(IngestOptions {
        mirror: &mirror,
        actor: &admin,
        zip_bytes: minimal_zip("org.cartoridge.contract", "1.2.0"),
        changelog: Some("v2".to_owned()),
        sign_if_unsigned: true,
        ip_address: None,
    })
    .await
    .expect("ingest v2");

    let res = app.get("/mirror/repository.json").await;
    res.assert_ok().assert_header("content-type", "application/json");
    let index = res.json();

    assert_only_allowed_keys(&index, &["schemaVersion", "repository", "extensions"], "root");
    assert_eq!(index["schemaVersion"], 1);

    let repo = &index["repository"];
    assert_only_allowed_keys(
        repo,
        &["id", "name", "description", "url", "generatedAt", "publicKeys"],
        "repository",
    );
    assert_eq!(repo["publicKeys"].as_array().map(Vec::len), Some(1));

    let ext = &index["extensions"][0];
    assert_only_allowed_keys(
        ext,
        &[
            "id",
            "name",
            "author",
            "latestVersion",
            "releases",
            "description",
            "license",
            "keywords",
            "iconUrl",
            "metadata",
        ],
        "extensionEntry",
    );
    assert_eq!(ext["latestVersion"], "1.2.0");

    let meta = &ext["metadata"]["cartoridge"];
    assert_eq!(meta["apiVersion"], "1.0");
    assert_eq!(meta["layers"].as_array().map(Vec::len), Some(2));
    assert!(meta.get("coverUrl").is_none());
    assert!(
        ext["iconUrl"]
            .as_str()
            .is_some_and(|u| u.ends_with("/assets/org.cartoridge.contract/icon"))
    );

    let rel = &ext["releases"][0];
    assert_only_allowed_keys(
        rel,
        &[
            "version",
            "downloadUrl",
            "sha256",
            "size",
            "requiredLibraryVersion",
            "requiredAppVersion",
            "platforms",
            "permissions",
            "signed",
            "publishedAt",
            "changelog",
            "deprecated",
        ],
        "releaseEntry",
    );
    assert_eq!(rel["version"], "1.2.0");
    assert_eq!(rel["sha256"], v2.release.sha256);
    assert_eq!(rel["size"], v2.release.size);

    assert_eq!(
        app::models::ExtensionRelease::find_or_fail(v2.release.id)
            .await?
            .downloads_count,
        0
    );

    let download = app.get("/mirror/packages/org.cartoridge.contract/1.2.0.zip").await;
    download
        .assert_ok()
        .assert_header("content-type", "application/zip")
        .assert_header("content-length", &v2.release.size.to_string())
        .assert_header("x-content-sha256", &v2.release.sha256)
        .assert_header_present("etag");
    assert_eq!(sha256_hex(download.bytes()), v2.release.sha256);
    assert_eq!(
        app::models::ExtensionRelease::find_or_fail(v2.release.id)
            .await?
            .downloads_count,
        1
    );

    app.get("/mirror/assets/org.cartoridge.contract/cover")
        .await
        .assert_not_found();
    app.get("/mirror/assets/org.cartoridge.contract/icon")
        .await
        .assert_ok()
        .assert_header("content-type", "image/webp");
    app.get(format!("/api/admin/extensions/{}/icon", v2.extension.id))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_header("content-type", "image/webp");

    // Deprecate v2 via admin API and verify cache invalidates immediately.
    app.post(format!("/api/admin/releases/{}/deprecate", v2.release.id))
        .acting_as(&admin)
        .await
        .assert_ok();

    let updated = app.get("/mirror/repository.json").await;
    updated.assert_ok();
    assert_eq!(updated.json()["extensions"][0]["latestVersion"], v1.release.version);

    // Slug route serves the same mirror with slug-prefixed URLs.
    let slug_res = app.get("/mirror/official/repository.json").await;
    slug_res.assert_ok();
    assert!(
        slug_res.json()["extensions"][0]["releases"][0]["downloadUrl"]
            .as_str()
            .unwrap_or_default()
            .contains("/mirror/official/packages/")
    );

    Ok(())
}

#[laravel::test]
async fn private_token_mirror_rejects_missing_or_wrong_token(app: Application) -> laravel::Result<()> {
    let raw_token = "super-secret-mirror-token";
    let token_hash = sha256_hex(raw_token.as_bytes());

    let _mirror = Mirror::factory()
        .private_token(token_hash)
        .state(|m, _| m.slug("private-ch").name("Private Channel"))
        .create()
        .await?;

    app.get("/mirror/private-ch/repository.json")
        .await
        .assert_unauthorized();

    app.get("/mirror/private-ch/repository.json")
        .header("authorization", "Bearer wrong-token")
        .await
        .assert_unauthorized();

    app.get("/mirror/private-ch/repository.json")
        .header("authorization", format!("Bearer {raw_token}"))
        .await
        .assert_ok()
        .assert_header("cache-control", "private, no-store");

    Ok(())
}
