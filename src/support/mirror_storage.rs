use laravel::storage::{self, Disk};
use thiserror::Error;

pub const MIRROR_DISK: &str = "mirror";

const ALLOWED_ASSET_EXTENSIONS: &[&str] = &["webp", "png", "jpg", "jpeg", "svg"];

#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum InvalidMirrorPath {
    #[error("storage path segment cannot be empty")]
    EmptySegment,
    #[error("storage path segment exceeds maximum length of 128 bytes")]
    SegmentTooLong,
    #[error("unsafe storage path segment: {0:?}")]
    UnsafeSegment(String),
    #[error("unsupported asset extension: {0:?}")]
    UnsupportedAssetExtension(String),
}

pub fn disk() -> laravel::Result<Disk> {
    storage::disk(MIRROR_DISK)
}

pub fn validate_segment(segment: &str) -> Result<(), InvalidMirrorPath> {
    if segment.is_empty() {
        return Err(InvalidMirrorPath::EmptySegment);
    }
    if segment.len() > 128 {
        return Err(InvalidMirrorPath::SegmentTooLong);
    }
    if segment == "."
        || segment == ".."
        || segment.starts_with('.')
        || segment.contains("..")
        || segment.contains('/')
        || segment.contains('\\')
        || segment.contains('\0')
        || !segment
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'_' | b'+' | b'-'))
    {
        return Err(InvalidMirrorPath::UnsafeSegment(segment.to_owned()));
    }

    Ok(())
}

pub fn archive_path(mirror_slug: &str, extension_id: &str, version: &str) -> Result<String, InvalidMirrorPath> {
    validate_segment(mirror_slug)?;
    validate_segment(extension_id)?;
    validate_segment(version)?;

    Ok(format!(
        "mirrors/{mirror_slug}/extensions/{extension_id}/releases/{version}.zip"
    ))
}

pub fn cover_path(mirror_slug: &str, extension_id: &str, image_ext: &str) -> Result<String, InvalidMirrorPath> {
    asset_path(mirror_slug, extension_id, "cover", image_ext)
}

pub fn icon_path(mirror_slug: &str, extension_id: &str, image_ext: &str) -> Result<String, InvalidMirrorPath> {
    asset_path(mirror_slug, extension_id, "icon", image_ext)
}

fn asset_path(mirror_slug: &str, extension_id: &str, kind: &str, image_ext: &str) -> Result<String, InvalidMirrorPath> {
    validate_segment(mirror_slug)?;
    validate_segment(extension_id)?;

    let ext = image_ext.trim().trim_start_matches('.').to_ascii_lowercase();
    if !ALLOWED_ASSET_EXTENSIONS.contains(&ext.as_str()) {
        return Err(InvalidMirrorPath::UnsupportedAssetExtension(image_ext.to_owned()));
    }

    Ok(format!(
        "mirrors/{mirror_slug}/extensions/{extension_id}/assets/{kind}.{ext}"
    ))
}
