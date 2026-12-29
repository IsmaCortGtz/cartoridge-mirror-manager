use laravel::http::{StatusCode, header};
use laravel::prelude::*;
use sha2::{Digest, Sha256};

use crate::actions::mirror_index;
use crate::models::{Extension, ExtensionRelease, Mirror, MirrorAccessMode};
use crate::support::mirror_storage;

pub async fn default_index(request: Request) -> laravel::Result<Response> {
    let mirror = find_default_mirror().await?;
    serve_index(mirror, request, false).await
}

pub async fn slug_index(Params(slug): Params<String>, request: Request) -> laravel::Result<Response> {
    let mirror = find_mirror_by_slug(&slug).await?;
    serve_index(mirror, request, true).await
}

pub async fn default_download(
    Params((extension_id, version_zip)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let mirror = find_default_mirror().await?;
    serve_download(mirror, &extension_id, &version_zip, request).await
}

pub async fn slug_download(
    Params((slug, extension_id, version_zip)): Params<(String, String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let mirror = find_mirror_by_slug(&slug).await?;
    serve_download(mirror, &extension_id, &version_zip, request).await
}

pub async fn default_cover(Params(extension_id): Params<String>, request: Request) -> laravel::Result<Response> {
    let mirror = find_default_mirror().await?;
    serve_asset(mirror, &extension_id, AssetKind::Cover, request).await
}

pub async fn slug_cover(
    Params((slug, extension_id)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let mirror = find_mirror_by_slug(&slug).await?;
    serve_asset(mirror, &extension_id, AssetKind::Cover, request).await
}

pub async fn default_icon(Params(extension_id): Params<String>, request: Request) -> laravel::Result<Response> {
    let mirror = find_default_mirror().await?;
    serve_asset(mirror, &extension_id, AssetKind::Icon, request).await
}

pub async fn slug_icon(
    Params((slug, extension_id)): Params<(String, String)>,
    request: Request,
) -> laravel::Result<Response> {
    let mirror = find_mirror_by_slug(&slug).await?;
    serve_asset(mirror, &extension_id, AssetKind::Icon, request).await
}

enum AssetKind {
    Cover,
    Icon,
}

async fn serve_index(mirror: Mirror, request: Request, use_slug_prefix: bool) -> laravel::Result<Response> {
    authorize_mirror(&mirror, &request)?;

    let base_url = mirror
        .public_url
        .clone()
        .unwrap_or_else(|| request.origin())
        .trim_end_matches('/')
        .to_owned();

    let body = mirror_index::cached_index_json(&mirror, &base_url, use_slug_prefix).await?;
    let cache_control = if mirror.access_mode == MirrorAccessMode::Token {
        "private, no-store"
    } else {
        "public, max-age=60"
    };

    Ok(Response::new(body)
        .with_header(header::CONTENT_TYPE.as_str(), "application/json")
        .with_header(header::CACHE_CONTROL.as_str(), cache_control))
}

async fn serve_download(
    mirror: Mirror,
    extension_id: &str,
    version_zip: &str,
    request: Request,
) -> laravel::Result<Response> {
    authorize_mirror(&mirror, &request)?;

    let version = version_zip.strip_suffix(".zip").or_abort(404)?;

    let extension = Extension::query()
        .filter(
            Extension::mirror_id.eq(mirror.id)
                & Extension::extension_id.eq(extension_id)
                & Extension::published.eq(true),
        )
        .first()
        .await?
        .or_abort(404)?;

    let release = ExtensionRelease::query()
        .filter(ExtensionRelease::extension_id.eq(extension.id) & ExtensionRelease::version.eq(version))
        .first()
        .await?
        .or_abort(404)?;

    let max_bytes = mirror.max_archive_bytes.max(1) as u64;
    let bytes = match mirror_storage::disk()?
        .get_with_limit(&release.archive_path, max_bytes)
        .await
    {
        Ok(data) => data,
        Err(err) if err.is::<laravel::storage::NotFound>() => return Err(laravel::abort(404)),
        Err(err) => return Err(err),
    };

    if request.method() != laravel::http::Method::HEAD {
        let _ = ExtensionRelease::query()
            .filter(ExtensionRelease::id.eq(release.id))
            .increment(ExtensionRelease::downloads_count, 1)
            .await;
    }

    let cache_control = if mirror.access_mode == MirrorAccessMode::Token {
        "private, max-age=3600"
    } else {
        "public, max-age=31536000, immutable"
    };

    Ok(Response::new(bytes)
        .with_header(header::CONTENT_TYPE.as_str(), "application/zip")
        .with_header(header::CONTENT_LENGTH.as_str(), release.size.to_string())
        .with_header(header::ETAG.as_str(), format!("\"{}\"", release.sha256))
        .with_header("x-content-sha256", release.sha256)
        .with_header(header::CACHE_CONTROL.as_str(), cache_control))
}

async fn serve_asset(
    mirror: Mirror,
    extension_id: &str,
    kind: AssetKind,
    request: Request,
) -> laravel::Result<Response> {
    authorize_mirror(&mirror, &request)?;

    let extension = Extension::query()
        .filter(
            Extension::mirror_id.eq(mirror.id)
                & Extension::extension_id.eq(extension_id)
                & Extension::published.eq(true),
        )
        .first()
        .await?
        .or_abort(404)?;

    let path = match kind {
        AssetKind::Cover => extension.cover_path.as_deref(),
        AssetKind::Icon => extension.icon_path.as_deref(),
    }
    .or_abort(404)?;

    let bytes = match mirror_storage::disk()?.get(path).await {
        Ok(data) => data,
        Err(err) if err.is::<laravel::storage::NotFound>() => return Err(laravel::abort(404)),
        Err(err) => return Err(err),
    };

    let content_type = content_type_for_path(path);
    let cache_control = if mirror.access_mode == MirrorAccessMode::Token {
        "private, max-age=3600"
    } else {
        "public, max-age=86400"
    };

    Ok(Response::new(bytes)
        .with_header(header::CONTENT_TYPE.as_str(), content_type)
        .with_header(header::CACHE_CONTROL.as_str(), cache_control))
}

async fn find_default_mirror() -> laravel::Result<Mirror> {
    Mirror::query()
        .filter(Mirror::is_default.eq(true) & Mirror::enabled.eq(true))
        .first()
        .await?
        .or_abort(404)
}

async fn find_mirror_by_slug(slug: &str) -> laravel::Result<Mirror> {
    Mirror::query()
        .filter(Mirror::slug.eq(slug) & Mirror::enabled.eq(true))
        .first()
        .await?
        .or_abort(404)
}

fn authorize_mirror(mirror: &Mirror, request: &Request) -> laravel::Result<()> {
    if mirror.access_mode != MirrorAccessMode::Token {
        return Ok(());
    }

    let Some(expected_hash) = mirror.read_token_hash.as_deref() else {
        return Err(laravel::abort(StatusCode::UNAUTHORIZED.as_u16()));
    };

    let header_name = mirror.read_token_header.to_ascii_lowercase();
    let Some(raw_header) = request.header(&header_name) else {
        return Err(laravel::abort(StatusCode::UNAUTHORIZED.as_u16()));
    };

    let token = if header_name == "authorization" {
        raw_header
            .strip_prefix("Bearer ")
            .or_else(|| raw_header.strip_prefix("bearer "))
            .unwrap_or(raw_header)
            .trim()
    } else {
        raw_header.trim()
    };

    let actual_hash = sha256_hex(token.as_bytes());
    if !constant_time_eq(actual_hash.as_bytes(), expected_hash.as_bytes()) {
        return Err(laravel::abort(StatusCode::UNAUTHORIZED.as_u16()));
    }

    Ok(())
}

fn content_type_for_path(path: &str) -> &'static str {
    match path.rsplit('.').next().map(str::to_ascii_lowercase).as_deref() {
        Some("webp") => "image/webp",
        Some("png") => "image/png",
        Some("jpg" | "jpeg") => "image/jpeg",
        Some("svg") => "image/svg+xml",
        _ => "application/octet-stream",
    }
}

fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0_u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}
