use std::collections::BTreeSet;

use laravel::cache;
use laravel::prelude::ToSpan;
use semver::Version;
use serde::Serialize;
use serde_json::{Value, json};

use crate::models::{Extension, ExtensionRelease, Mirror, SigningKey};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryIndex {
    pub schema_version: u8,
    pub repository: RepositoryMetadata,
    pub extensions: Vec<RepositoryExtensionEntry>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryMetadata {
    pub id: String,
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub generated_at: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub public_keys: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryExtensionEntry {
    pub id: String,
    pub name: String,
    pub author: String,
    pub latest_version: String,
    pub releases: Vec<RepositoryRelease>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub license: Option<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub keywords: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<Value>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RepositoryRelease {
    pub version: String,
    pub download_url: String,
    pub sha256: String,
    pub size: i64,
    pub required_library_version: String,
    pub required_app_version: String,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub platforms: Vec<String>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub permissions: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub signed: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub published_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub changelog: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub deprecated: Option<bool>,
}

pub async fn cached_index_json(mirror: &Mirror, base_url: &str, use_slug_prefix: bool) -> laravel::Result<String> {
    let ver_key = version_cache_key(mirror.id);
    let version = cache::get::<u64>(&ver_key).await?.unwrap_or(0);
    let cache_key = format!("mirror_index:{}:{version}:{use_slug_prefix}:{base_url}", mirror.id);

    if let Some(cached) = cache::get::<String>(&cache_key).await? {
        return Ok(cached);
    }

    let built = build_index_json(mirror, base_url, use_slug_prefix).await?;
    cache::put(&cache_key, &built, 5.minutes()).await?;
    Ok(built)
}

pub async fn invalidate_mirror_cache(mirror_id: i64) -> laravel::Result<()> {
    let ver_key = version_cache_key(mirror_id);
    let next = cache::get::<u64>(&ver_key).await?.unwrap_or(0).saturating_add(1);
    cache::put(&ver_key, next, 24.hours()).await?;
    Ok(())
}

pub async fn build_index_json(mirror: &Mirror, base_url: &str, use_slug_prefix: bool) -> laravel::Result<String> {
    let trimmed_base = base_url.trim_end_matches('/');
    let prefix = if use_slug_prefix {
        format!("{trimmed_base}/mirror/{}", mirror.slug)
    } else {
        format!("{trimmed_base}/mirror")
    };

    let keys = SigningKey::query()
        .filter(SigningKey::mirror_id.eq(mirror.id) & SigningKey::enabled.eq(true))
        .get()
        .await?;
    let public_keys: Vec<String> = keys
        .into_iter()
        .map(|key| key.public_key)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();

    let extensions = Extension::query()
        .filter(Extension::mirror_id.eq(mirror.id) & Extension::published.eq(true))
        .order_by(Extension::id.asc())
        .with(Extension::releases)
        .get()
        .await?;

    let mut entries = Vec::new();
    for ext in extensions {
        if ext.releases.is_empty() {
            continue;
        }

        let mut sorted_releases: Vec<&ExtensionRelease> = ext.releases.iter().collect();
        sorted_releases.sort_by(|left, right| compare_versions_desc(&left.version, &right.version));

        let latest_version = sorted_releases
            .iter()
            .find(|rel| !rel.deprecated)
            .or_else(|| sorted_releases.first())
            .map(|rel| rel.version.clone())
            .unwrap_or_default();

        let releases: Vec<RepositoryRelease> = sorted_releases
            .into_iter()
            .map(|rel| RepositoryRelease {
                version: rel.version.clone(),
                download_url: format!("{prefix}/packages/{}/{}.zip", ext.extension_id, rel.version),
                sha256: rel.sha256.clone(),
                size: rel.size,
                required_library_version: rel.required_library_version.clone(),
                required_app_version: rel.required_app_version.clone(),
                platforms: rel.platforms.0.clone(),
                permissions: rel.permissions.0.clone(),
                signed: Some(rel.signed),
                published_at: rel.published_at.as_ref().map(ToString::to_string),
                changelog: rel.changelog.clone(),
                deprecated: if rel.deprecated { Some(true) } else { None },
            })
            .collect();

        let icon_url = ext
            .icon_path
            .as_ref()
            .map(|_| format!("{prefix}/assets/{}/icon", ext.extension_id));

        let metadata = build_extension_metadata(&ext, &prefix);

        entries.push(RepositoryExtensionEntry {
            id: ext.extension_id.clone(),
            name: ext.name.clone(),
            author: ext.author.clone(),
            latest_version,
            releases,
            description: ext.description.clone(),
            license: ext.license.clone(),
            keywords: ext.keywords.0.clone(),
            icon_url,
            metadata,
        });
    }

    let index = RepositoryIndex {
        schema_version: 1,
        repository: RepositoryMetadata {
            id: mirror.slug.clone(),
            name: mirror.name.clone(),
            description: mirror.description.clone(),
            url: Some(format!("{prefix}/repository.json")),
            generated_at: Some(laravel::now().timestamp().to_string()),
            public_keys,
        },
        extensions: entries,
    };

    serde_json::to_string(&index).map_err(|err| laravel::Error::msg(format!("failed to serialize index: {err}")))
}

fn build_extension_metadata(ext: &Extension, prefix: &str) -> Option<Value> {
    let mut metadata = ext.metadata.clone();
    if ext.cover_path.is_some() {
        let cover_url = format!("{prefix}/assets/{}/cover", ext.extension_id);
        if let Some(root) = metadata.as_object_mut() {
            let entry = root.entry("cartoridge").or_insert_with(|| json!({}));
            if let Some(cartoridge) = entry.as_object_mut() {
                cartoridge.insert("coverUrl".to_owned(), Value::String(cover_url));
            }
        }
    }

    match metadata {
        Value::Object(map) if map.is_empty() => None,
        Value::Null => None,
        other => Some(other),
    }
}

fn compare_versions_desc(left: &str, right: &str) -> std::cmp::Ordering {
    match (Version::parse(left), Version::parse(right)) {
        (Ok(a), Ok(b)) => b.cmp(&a),
        _ => right.cmp(left),
    }
}

fn version_cache_key(mirror_id: i64) -> String {
    format!("mirror_index_ver:{mirror_id}")
}
