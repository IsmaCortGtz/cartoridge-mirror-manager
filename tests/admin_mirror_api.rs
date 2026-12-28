use std::io::{Cursor, Write};

use app::models::User;
use app::support::mirror_storage::MIRROR_DISK;
use laravel::http::client::Attachment;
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

fn minimal_zip(id: &str, version: &str) -> Vec<u8> {
    let cover_bytes = b"webp-bytes";
    let manifest = json!({
        "manifestVersion": 1,
        "id": id,
        "name": "API Realm",
        "version": version,
        "author": "QA",
        "requiredLibraryVersion": ">=0.2.0",
        "requiredAppVersion": ">=1.0.0",
        "icon": "assets/cover.webp",
        "permissions": [],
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
                "i18n": { "defaultLocale": "en", "supportedLocales": ["en"] },
                "dataSource": { "type": "json", "path": "assets/cover.webp" },
                "layers": [{ "id": "surface" }],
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

#[laravel::test]
async fn admin_can_manage_mirrors_upload_releases_and_gc_storage(app: Application) -> laravel::Result<()> {
    let fake_disk = storage::fake(MIRROR_DISK)?;
    let admin = User::factory().admin().with_two_factor().create().await?;

    let mirror_res = app
        .post("/api/admin/mirrors")
        .acting_as(&admin)
        .json(json!({
            "slug": "official",
            "name": "Official Mirror",
            "is_default": true,
            "access_mode": "token"
        }))
        .await;
    mirror_res
        .assert_created()
        .assert_json_path("mirror.slug", "official")
        .assert_json_path("mirror.is_default", true)
        .assert_json_path("mirror.access_mode", "token");
    let mirror_json = mirror_res.json();
    let mirror_id = mirror_json["mirror"]["id"].as_i64().unwrap();
    assert!(
        mirror_json["plain_read_token"]
            .as_str()
            .is_some_and(|tok| tok.len() == 64)
    );

    let key_res = app
        .post(format!("/api/admin/mirrors/{mirror_id}/signing-keys"))
        .acting_as(&admin)
        .json(json!({ "label": "Primary Server Key", "generate": true }))
        .await;
    key_res
        .assert_created()
        .assert_json_path("signing_key.server_managed", true);
    let key_id = key_res.json()["signing_key"]["id"].as_i64().unwrap();

    let zip_bytes = minimal_zip("org.cartoridge.apirealm", "1.0.0");
    let upload_res = app
        .post(format!("/api/admin/mirrors/{mirror_id}/releases"))
        .acting_as(&admin)
        .attach("archive", Attachment::from_data(zip_bytes, "apirealm-1.0.0.zip"))
        .form([("sign_if_unsigned", "true"), ("changelog", "First upload")])
        .await;
    upload_res
        .assert_created()
        .assert_json_path("release.version", "1.0.0")
        .assert_json_path("release.signed", true);

    let release_json = upload_res.json();
    let release_id = release_json["release"]["id"].as_i64().unwrap();
    let archive_path = release_json["release"]["archive_path"].as_str().unwrap().to_owned();
    fake_disk.assert_exists(&archive_path).await;

    app.post(format!("/api/admin/releases/{release_id}/deprecate"))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("release.deprecated", true);

    app.post(format!("/api/admin/releases/{release_id}/undeprecate"))
        .acting_as(&admin)
        .await
        .assert_ok()
        .assert_json_path("release.deprecated", false);

    app.delete(format!("/api/admin/releases/{release_id}"))
        .acting_as(&admin)
        .password_confirmed()
        .await
        .assert_no_content();
    fake_disk.assert_missing(&archive_path).await;

    app.delete(format!("/api/admin/signing-keys/{key_id}"))
        .acting_as(&admin)
        .password_confirmed()
        .await
        .assert_no_content();

    Ok(())
}
