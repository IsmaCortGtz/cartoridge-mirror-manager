use std::path::Path;

use app::models::User;
use app::support::mirror_storage::MIRROR_DISK;
use laravel::http::client::Attachment;
use laravel::model::create;
use laravel::storage;
use laravel::testing::prelude::*;
use serde_json::json;
use sha2::{Digest, Sha256};

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

#[laravel::test]
async fn full_e2e_auth_2fa_mirror_upload_download_and_docs_flow(app: Application) -> laravel::Result<()> {
    let _fake_disk = storage::fake(MIRROR_DISK)?;

    // 1. Unauthenticated requests to admin APIs must return 401.
    app.get("/api/admin/dashboard").await.assert_unauthorized();
    app.get("/api/admin/audit-events").await.assert_unauthorized();

    // 2. Create an admin user without 2FA enrolled yet.
    let admin = create!(User::factory().admin() {
        username: "e2e_admin",
        password: "strong-password-123",
    })
    .await?;

    // 3. Log in and verify strict session cookie attributes.
    let login = app
        .post("/api/auth/login")
        .json(json!({
            "username": "e2e_admin",
            "password": "strong-password-123",
            "remember": false,
        }))
        .await;
    login
        .assert_ok()
        .assert_json_path("two_factor", false)
        .assert_json_path("user.requires_two_factor_setup", true);

    let set_cookies = login
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|v| v.to_str().ok())
        .collect::<Vec<_>>();
    assert!(
        set_cookies
            .iter()
            .any(|c| c.to_ascii_lowercase().contains("httponly") && c.to_ascii_lowercase().contains("samesite=strict")),
        "expected HttpOnly and SameSite=Strict on session cookie, got: {set_cookies:?}"
    );

    // 4. Un-enrolled user is blocked from admin routes.
    app.get("/api/admin/dashboard")
        .with_cookies_from(&login)
        .await
        .assert_forbidden()
        .assert_json_path("error", "two_factor_enrollment_required");
    app.get("/api/admin/mirrors")
        .with_cookies_from(&login)
        .await
        .assert_forbidden()
        .assert_json_path("error", "two_factor_enrollment_required");

    // 5. Enroll mandatory TOTP 2FA and receive 8 recovery codes.
    let setup = app.post("/api/auth/two-factor/setup").with_cookies_from(&login).await;
    setup.assert_ok();

    let confirm = app
        .post("/api/auth/two-factor/confirm")
        .with_cookies_from(&setup)
        .json(json!({ "code": setup.two_factor_code() }))
        .await;
    confirm.assert_ok().assert_json_path("enabled", true);
    let recovery_codes = confirm.json()["recoveryCodes"]
        .as_array()
        .expect("recoveryCodes array")
        .len();
    assert_eq!(recovery_codes, 8);

    // 6. Enrolled admin can access dashboard and audit events.
    let dashboard = app.get("/api/admin/dashboard").with_cookies_from(&confirm).await;
    dashboard.assert_ok();
    let dash_json = dashboard.json();
    assert!(dash_json["counts"].is_object());
    assert!(dash_json["mirrors"].is_array());
    assert!(
        dash_json["recent_audit_events"]
            .as_array()
            .is_some_and(|events| !events.is_empty())
    );

    app.get("/api/admin/audit-events")
        .with_cookies_from(&confirm)
        .await
        .assert_ok();

    // 7. Maintainer RBAC check: forbidden from audit-events and empty recent_audit_events on dashboard.
    let maintainer = User::factory().with_two_factor().create().await?;
    app.get("/api/admin/audit-events")
        .acting_as(&maintainer)
        .await
        .assert_forbidden();
    let maint_dashboard = app.get("/api/admin/dashboard").acting_as(&maintainer).await;
    maint_dashboard.assert_ok();
    assert!(
        maint_dashboard.json()["recent_audit_events"]
            .as_array()
            .is_some_and(|events| events.is_empty())
    );

    // 8. End-to-end mirror creation, sample-realm.zip upload, repository.json & download verification.
    let mirror_res = app
        .post("/api/admin/mirrors")
        .with_cookies_from(&confirm)
        .json(json!({
            "slug": "e2e-public",
            "name": "E2E Public Mirror",
            "is_default": true,
            "access_mode": "public",
        }))
        .await;
    mirror_res.assert_created();
    let mirror_id = mirror_res.json()["mirror"]["id"].as_i64().unwrap();

    let fixture_path = Path::new("../CartoRidge/fixtures/sample-realm/dist/sample-realm.zip");
    assert!(
        fixture_path.exists(),
        "expected CartoRidge fixture at {}",
        fixture_path.display()
    );
    let zip_bytes = std::fs::read(fixture_path).expect("read sample-realm.zip");

    let upload_res = app
        .post(format!("/api/admin/mirrors/{mirror_id}/releases"))
        .with_cookies_from(&confirm)
        .attach("archive", Attachment::from_data(zip_bytes, "sample-realm.zip"))
        .form([("sign_if_unsigned", "true"), ("changelog", "E2E fixture upload")])
        .await;
    upload_res
        .assert_created()
        .assert_json_path("extension.extension_id", "com.cartoridge.sample-realm");
    let uploaded_version = upload_res.json()["release"]["version"]
        .as_str()
        .expect("uploaded version")
        .to_owned();

    // Fetch default and slug-scoped repository.json
    let default_index = app.get("/mirror/repository.json").await;
    default_index.assert_ok().assert_json_path("schemaVersion", 1);

    let slug_index = app.get("/mirror/e2e-public/repository.json").await;
    slug_index.assert_ok().assert_json_path("schemaVersion", 1);
    let index_json = slug_index.json();
    let extensions = index_json["extensions"].as_array().expect("extensions array");
    let sample_ext = extensions
        .iter()
        .find(|ext| ext["id"] == "com.cartoridge.sample-realm")
        .expect("sample-realm extension in index");
    let release_entry = sample_ext["releases"]
        .as_array()
        .expect("releases array")
        .first()
        .expect("first release entry");
    let expected_sha = release_entry["sha256"].as_str().expect("sha256 in release entry");

    let download = app
        .get(format!(
            "/mirror/e2e-public/packages/com.cartoridge.sample-realm/{uploaded_version}.zip"
        ))
        .await;
    download.assert_ok();
    let actual_sha = sha256_hex(download.bytes());
    assert_eq!(actual_sha, expected_sha);

    // 9. Public docs portal serves HTML page and API JSON.
    app.get("/docs").await.assert_ok();
    let doc_api = app.get("/api/docs/deployment").await;
    doc_api.assert_ok();
    assert!(
        doc_api.json()["doc"]["html"]
            .as_str()
            .is_some_and(|html| html.contains("Production Checklist"))
    );

    let _ = admin;
    Ok(())
}
