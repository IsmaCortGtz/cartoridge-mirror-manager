use app::support::mirror_storage::{self, InvalidMirrorPath, MIRROR_DISK};
use laravel::storage;
use laravel::testing::prelude::*;

#[laravel::test]
fn valid_mirror_paths_are_generated_deterministically() -> Result<(), InvalidMirrorPath> {
    assert_eq!(
        mirror_storage::archive_path("official", "org.cartoridge.sample", "1.2.3+build.1")?,
        "mirrors/official/extensions/org.cartoridge.sample/releases/1.2.3+build.1.zip"
    );
    assert_eq!(
        mirror_storage::cover_path("official", "org.cartoridge.sample", ".WEBP")?,
        "mirrors/official/extensions/org.cartoridge.sample/assets/cover.webp"
    );
    assert_eq!(
        mirror_storage::icon_path("official", "org.cartoridge.sample", "png")?,
        "mirrors/official/extensions/org.cartoridge.sample/assets/icon.png"
    );

    Ok(())
}

#[laravel::test]
fn unsafe_segments_and_extensions_are_rejected() {
    for bad in [
        "",
        "..",
        ".",
        "../etc",
        "a/b",
        "a\\b",
        ".hidden",
        "foo\0bar",
        "bad..id",
        "has space",
    ] {
        assert!(
            mirror_storage::validate_segment(bad).is_err(),
            "expected rejection for {bad:?}"
        );
        assert!(mirror_storage::archive_path(bad, "ext", "1.0.0").is_err());
    }

    assert!(mirror_storage::validate_segment(&"a".repeat(129)).is_err());
    assert!(mirror_storage::cover_path("official", "ext", "exe").is_err());
    assert!(mirror_storage::icon_path("official", "ext", "html").is_err());
}

#[laravel::test]
async fn mirror_disk_round_trips_and_blocks_traversal(app: Application) -> laravel::Result<()> {
    let fake_disk = storage::fake(MIRROR_DISK)?;
    let path = mirror_storage::archive_path("official", "sample-realm", "1.0.0")?;
    let payload = b"zip-payload-bytes";

    mirror_storage::disk()?.put(&path, payload.as_slice()).await?;
    fake_disk.assert_exists(&path).await;
    fake_disk.assert_contents(&path, payload).await;

    let read_back = mirror_storage::disk()?.get(&path).await?;
    assert_eq!(read_back.as_ref(), payload);

    mirror_storage::disk()?.delete(&path).await?;
    fake_disk.assert_missing(&path).await;

    let escape = mirror_storage::disk()?.put("../escape.zip", "nope").await;
    assert!(escape.is_err());

    let _ = app;
    Ok(())
}
