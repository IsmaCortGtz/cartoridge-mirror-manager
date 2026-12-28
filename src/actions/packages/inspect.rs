use std::collections::{HashMap, HashSet};
use std::io::{Cursor, Read};

use semver::Version;
use serde::Deserialize;
use serde_json::{Value, json};
use thiserror::Error;
use zip::ZipArchive;

use crate::actions::packages::signing::{VerifiedSignature, sha256_hex, verify_manifest_signature};

#[derive(Clone, Debug)]
pub struct PackageLimits {
    pub max_archive_bytes: usize,
    pub max_entries: usize,
    pub max_uncompressed_bytes: u64,
    pub max_compression_ratio: f64,
}

impl Default for PackageLimits {
    fn default() -> Self {
        Self {
            max_archive_bytes: 268_435_456,
            max_entries: 4096,
            max_uncompressed_bytes: 1_073_741_824,
            max_compression_ratio: 100.0,
        }
    }
}

#[derive(Debug, Error)]
pub enum PackageError {
    #[error("invalid zip archive: {0}")]
    InvalidArchive(String),
    #[error("archive exceeds maximum allowed size of {0} bytes")]
    ArchiveTooLarge(usize),
    #[error("archive exceeds maximum entry count of {0}")]
    TooManyEntries(usize),
    #[error("archive exceeds maximum uncompressed size of {0} bytes")]
    UncompressedTooLarge(u64),
    #[error("archive entry '{0}' exceeds maximum compression ratio")]
    CompressionRatioExceeded(String),
    #[error("encrypted zip entries are not allowed: '{0}'")]
    EncryptedEntry(String),
    #[error("symlink entries are not allowed: '{0}'")]
    SymlinkEntry(String),
    #[error("unsafe zip entry path rejected: '{0}'")]
    UnsafePath(String),
    #[error("duplicate zip entry detected: '{0}'")]
    DuplicateEntry(String),
    #[error("manifest.json is missing from archive")]
    MissingManifest,
    #[error("invalid manifest.json: {0}")]
    InvalidManifest(String),
    #[error("invalid metadata.cartoridge: {0}")]
    InvalidCartoRidgeMetadata(String),
    #[error("orphan file not declared in manifest: '{0}'")]
    OrphanFile(String),
    #[error("declared file missing from archive: '{0}'")]
    MissingDeclaredFile(String),
    #[error("integrity hash mismatch for '{path}': expected {expected}, got {actual}")]
    HashMismatch {
        path: String,
        expected: String,
        actual: String,
    },
    #[error("file size mismatch for '{path}': expected {expected}, got {actual}")]
    SizeMismatch { path: String, expected: u64, actual: u64 },
    #[error("invalid signature: {0}")]
    InvalidSignature(String),
}

#[derive(Clone, Debug)]
pub struct InspectedPackage {
    pub id: String,
    pub name: String,
    pub version: String,
    pub author: String,
    pub required_library_version: String,
    pub required_app_version: String,
    pub description: Option<String>,
    pub license: Option<String>,
    pub keywords: Vec<String>,
    pub permissions: Vec<String>,
    pub cartoridge_preview: Value,
    pub archive_sha256: String,
    pub archive_size: i64,
    pub signature: Option<VerifiedSignature>,
    pub extracted_cover: Option<(String, Vec<u8>)>,
    pub extracted_icon: Option<(String, Vec<u8>)>,
    pub manifest_bytes: Vec<u8>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct RawManifest {
    manifest_version: u32,
    id: String,
    name: String,
    version: String,
    author: String,
    required_library_version: String,
    required_app_version: String,
    description: Option<String>,
    license: Option<String>,
    #[serde(default)]
    keywords: Vec<String>,
    icon: Option<String>,
    #[serde(default)]
    permissions: Vec<String>,
    #[serde(default)]
    assets: Vec<RawFileEntry>,
    #[serde(default)]
    functions: Vec<RawFileEntry>,
    metadata: Option<Value>,
}

#[derive(Debug, Deserialize)]
struct RawFileEntry {
    path: String,
    sha256: String,
    size: u64,
}

pub fn inspect_zip(zip_bytes: &[u8], limits: &PackageLimits) -> Result<InspectedPackage, PackageError> {
    if zip_bytes.len() > limits.max_archive_bytes {
        return Err(PackageError::ArchiveTooLarge(limits.max_archive_bytes));
    }

    let mut archive =
        ZipArchive::new(Cursor::new(zip_bytes)).map_err(|err| PackageError::InvalidArchive(err.to_string()))?;

    if archive.len() > limits.max_entries {
        return Err(PackageError::TooManyEntries(limits.max_entries));
    }

    let mut seen_paths = HashSet::new();
    let mut entries: HashMap<String, Vec<u8>> = HashMap::new();
    let mut total_uncompressed: u64 = 0;

    for index in 0..archive.len() {
        let mut entry = archive
            .by_index(index)
            .map_err(|err| PackageError::InvalidArchive(err.to_string()))?;
        let name = entry.name().to_owned();

        if entry.encrypted() {
            return Err(PackageError::EncryptedEntry(name));
        }

        if let Some(mode) = entry.unix_mode()
            && (mode & 0o170000) == 0o120000
        {
            return Err(PackageError::SymlinkEntry(name));
        }

        validate_entry_path(&name)?;

        if entry.is_dir() {
            continue;
        }

        if !seen_paths.insert(name.clone()) {
            return Err(PackageError::DuplicateEntry(name));
        }

        let declared_size = entry.size();
        let compressed_size = entry.compressed_size();
        total_uncompressed = total_uncompressed.saturating_add(declared_size);
        if total_uncompressed > limits.max_uncompressed_bytes {
            return Err(PackageError::UncompressedTooLarge(limits.max_uncompressed_bytes));
        }

        if declared_size >= 4096 && compressed_size > 0 {
            let ratio = declared_size as f64 / compressed_size as f64;
            if ratio > limits.max_compression_ratio {
                return Err(PackageError::CompressionRatioExceeded(name));
            }
        }

        let mut buf = Vec::with_capacity(declared_size.min(64 * 1024 * 1024) as usize);
        entry
            .read_to_end(&mut buf)
            .map_err(|err| PackageError::InvalidArchive(err.to_string()))?;

        if buf.len() as u64 != declared_size {
            return Err(PackageError::SizeMismatch {
                path: name,
                expected: declared_size,
                actual: buf.len() as u64,
            });
        }

        entries.insert(name, buf);
    }

    let manifest_bytes = entries.remove("manifest.json").ok_or(PackageError::MissingManifest)?;
    let sig_bytes = entries.remove("manifest.sig");

    let manifest: RawManifest =
        serde_json::from_slice(&manifest_bytes).map_err(|err| PackageError::InvalidManifest(err.to_string()))?;

    validate_manifest_core(&manifest)?;
    let (cartoridge_preview, cover_asset) = validate_and_extract_cartoridge(manifest.metadata.as_ref())?;

    let mut declared_paths = HashSet::new();
    for declared in manifest.assets.iter().chain(manifest.functions.iter()) {
        validate_entry_path(&declared.path)?;
        declared_paths.insert(declared.path.clone());

        let bytes = entries
            .get(&declared.path)
            .ok_or_else(|| PackageError::MissingDeclaredFile(declared.path.clone()))?;

        if bytes.len() as u64 != declared.size {
            return Err(PackageError::SizeMismatch {
                path: declared.path.clone(),
                expected: declared.size,
                actual: bytes.len() as u64,
            });
        }

        let actual_sha = sha256_hex(bytes);
        if actual_sha != declared.sha256.to_ascii_lowercase() {
            return Err(PackageError::HashMismatch {
                path: declared.path.clone(),
                expected: declared.sha256.clone(),
                actual: actual_sha,
            });
        }
    }

    for actual_path in entries.keys() {
        if !declared_paths.contains(actual_path) {
            return Err(PackageError::OrphanFile(actual_path.clone()));
        }
    }

    let signature = match sig_bytes {
        Some(bytes) => Some(verify_manifest_signature(&manifest_bytes, &bytes)?),
        None => None,
    };

    let extracted_cover = cover_asset.and_then(|path| extract_asset(&entries, &path));
    let extracted_icon = manifest.icon.as_deref().and_then(|path| extract_asset(&entries, path));

    Ok(InspectedPackage {
        id: manifest.id,
        name: manifest.name,
        version: manifest.version,
        author: manifest.author,
        required_library_version: manifest.required_library_version,
        required_app_version: manifest.required_app_version,
        description: manifest.description,
        license: manifest.license,
        keywords: manifest.keywords,
        permissions: manifest.permissions,
        cartoridge_preview,
        archive_sha256: sha256_hex(zip_bytes),
        archive_size: zip_bytes.len() as i64,
        signature,
        extracted_cover,
        extracted_icon,
        manifest_bytes,
    })
}

fn validate_entry_path(path: &str) -> Result<(), PackageError> {
    if path.is_empty()
        || path.starts_with('/')
        || path.starts_with('\\')
        || path.contains('\\')
        || path.contains('\0')
        || path.split('/').any(|seg| seg == "..")
    {
        return Err(PackageError::UnsafePath(path.to_owned()));
    }
    Ok(())
}

fn validate_manifest_core(manifest: &RawManifest) -> Result<(), PackageError> {
    if manifest.manifest_version != 1 {
        return Err(PackageError::InvalidManifest(format!(
            "unsupported manifestVersion {}",
            manifest.manifest_version
        )));
    }
    if manifest.id.len() < 3 || !is_safe_id(&manifest.id) {
        return Err(PackageError::InvalidManifest(format!(
            "invalid extension id '{}'",
            manifest.id
        )));
    }
    if manifest.name.trim().is_empty() || manifest.name.len() > 128 {
        return Err(PackageError::InvalidManifest(
            "name must be 1..=128 characters".to_owned(),
        ));
    }
    if manifest.author.trim().is_empty() || manifest.author.len() > 128 {
        return Err(PackageError::InvalidManifest(
            "author must be 1..=128 characters".to_owned(),
        ));
    }
    Version::parse(&manifest.version)
        .map_err(|err| PackageError::InvalidManifest(format!("invalid SemVer version: {err}")))?;
    if manifest.required_library_version.trim().is_empty() {
        return Err(PackageError::InvalidManifest(
            "requiredLibraryVersion is required".to_owned(),
        ));
    }
    if manifest.required_app_version.trim().is_empty() {
        return Err(PackageError::InvalidManifest(
            "requiredAppVersion is required".to_owned(),
        ));
    }
    Ok(())
}

fn validate_and_extract_cartoridge(metadata: Option<&Value>) -> Result<(Value, Option<String>), PackageError> {
    let meta = metadata
        .and_then(|value| value.get("cartoridge"))
        .and_then(Value::as_object)
        .ok_or_else(|| PackageError::InvalidCartoRidgeMetadata("missing metadata.cartoridge object".to_owned()))?;

    let api_version = meta
        .get("apiVersion")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .ok_or_else(|| PackageError::InvalidCartoRidgeMetadata("missing apiVersion".to_owned()))?;

    let game = meta
        .get("game")
        .and_then(Value::as_object)
        .ok_or_else(|| PackageError::InvalidCartoRidgeMetadata("missing game object".to_owned()))?;
    if game
        .get("titleKey")
        .and_then(Value::as_str)
        .is_none_or(|v| v.trim().is_empty())
    {
        return Err(PackageError::InvalidCartoRidgeMetadata(
            "missing game.titleKey".to_owned(),
        ));
    }

    let i18n = meta
        .get("i18n")
        .and_then(Value::as_object)
        .ok_or_else(|| PackageError::InvalidCartoRidgeMetadata("missing i18n object".to_owned()))?;
    if i18n
        .get("defaultLocale")
        .and_then(Value::as_str)
        .is_none_or(|v| v.trim().len() < 2)
    {
        return Err(PackageError::InvalidCartoRidgeMetadata(
            "missing or invalid i18n.defaultLocale".to_owned(),
        ));
    }
    let supported_locales: Vec<String> = i18n
        .get("supportedLocales")
        .and_then(Value::as_array)
        .filter(|arr| !arr.is_empty())
        .map(|arr| arr.iter().filter_map(Value::as_str).map(str::to_owned).collect())
        .ok_or_else(|| PackageError::InvalidCartoRidgeMetadata("missing i18n.supportedLocales".to_owned()))?;

    if meta.get("dataSource").and_then(Value::as_object).is_none() {
        return Err(PackageError::InvalidCartoRidgeMetadata(
            "missing dataSource object".to_owned(),
        ));
    }

    let layers = meta
        .get("layers")
        .and_then(Value::as_array)
        .filter(|arr| !arr.is_empty())
        .ok_or_else(|| PackageError::InvalidCartoRidgeMetadata("layers must be a non-empty array".to_owned()))?;

    if meta
        .get("categories")
        .and_then(Value::as_array)
        .is_none_or(Vec::is_empty)
    {
        return Err(PackageError::InvalidCartoRidgeMetadata(
            "categories must be a non-empty array".to_owned(),
        ));
    }

    let cover_asset = game
        .get("coverAsset")
        .and_then(Value::as_str)
        .filter(|value| !value.trim().is_empty())
        .map(str::to_owned);

    let preview = json!({
        "apiVersion": api_version,
        "supportedLocales": supported_locales,
        "layerCount": layers.len(),
    });

    Ok((preview, cover_asset))
}

fn extract_asset(entries: &HashMap<String, Vec<u8>>, path: &str) -> Option<(String, Vec<u8>)> {
    let bytes = entries.get(path)?;
    let ext = path.rsplit('.').next()?.to_ascii_lowercase();
    if !matches!(ext.as_str(), "webp" | "png" | "jpg" | "jpeg" | "svg") {
        return None;
    }
    Some((ext, bytes.clone()))
}

fn is_safe_id(id: &str) -> bool {
    let mut prev_sep = true;
    for byte in id.bytes() {
        if byte.is_ascii_lowercase() || byte.is_ascii_digit() {
            prev_sep = false;
        } else if matches!(byte, b'.' | b'_' | b'-') && !prev_sep {
            prev_sep = true;
        } else {
            return false;
        }
    }
    !prev_sep
}
