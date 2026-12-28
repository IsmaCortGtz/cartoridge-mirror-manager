use std::net::IpAddr;

use laravel::db::Json;
use laravel::model::{create, update};
use serde_json::json;
use thiserror::Error;

use crate::actions::audit::{self, AuditEntry};
use crate::actions::mirror_index;
use crate::actions::packages::{PackageError, PackageLimits, inspect_zip, signing};
use crate::models::{Extension, ExtensionRelease, Mirror, SigningKey, User};
use crate::support::mirror_storage::{self, InvalidMirrorPath};

pub struct IngestOptions<'a> {
    pub mirror: &'a Mirror,
    pub actor: &'a User,
    pub zip_bytes: Vec<u8>,
    pub changelog: Option<String>,
    pub sign_if_unsigned: bool,
    pub ip_address: Option<IpAddr>,
}

pub struct IngestedRelease {
    pub extension: Extension,
    pub release: ExtensionRelease,
    pub generated_key: Option<SigningKey>,
}

#[derive(Debug, Error)]
pub enum IngestError {
    #[error(transparent)]
    Package(#[from] PackageError),
    #[error(transparent)]
    Path(#[from] InvalidMirrorPath),
    #[error("unsigned packages are disabled for this mirror")]
    UnsignedNotAllowed,
    #[error("release version '{0}' already exists for this extension")]
    DuplicateVersion(String),
    #[error("{0}")]
    Framework(laravel::Error),
}

impl From<laravel::Error> for IngestError {
    fn from(err: laravel::Error) -> Self {
        Self::Framework(err)
    }
}

pub async fn ingest_release(options: IngestOptions<'_>) -> Result<IngestedRelease, IngestError> {
    let limits = PackageLimits {
        max_archive_bytes: options.mirror.max_archive_bytes.max(1) as usize,
        ..PackageLimits::default()
    };

    let mut zip_bytes = options.zip_bytes;
    let mut inspected = inspect_zip(&zip_bytes, &limits)?;
    let mut generated_key = None;

    if inspected.signature.is_none() {
        if options.sign_if_unsigned || options.mirror.default_sign_uploads {
            let existing_extension = Extension::query()
                .filter(Extension::mirror_id.eq(options.mirror.id) & Extension::extension_id.eq(&inspected.id))
                .first()
                .await?;

            let (signing_key, newly_generated) = resolve_or_generate_signing_key(
                options.mirror,
                existing_extension.as_ref(),
                options.actor,
                options.ip_address,
            )
            .await?;
            if newly_generated {
                generated_key = Some(signing_key.clone());
            }

            let private_key = signing_key
                .encrypted_private_key
                .as_deref()
                .expect("server-managed signing key must contain private key");
            let (sig_bytes, _verified) = signing::sign_manifest_bytes(&inspected.manifest_bytes, private_key)?;
            zip_bytes = signing::embed_signature_in_zip(&zip_bytes, &sig_bytes)?;
            inspected = inspect_zip(&zip_bytes, &limits)?;
        } else if !options.mirror.allow_unsigned_uploads {
            return Err(IngestError::UnsignedNotAllowed);
        }
    }

    let mut extension = match Extension::query()
        .filter(Extension::mirror_id.eq(options.mirror.id) & Extension::extension_id.eq(&inspected.id))
        .first()
        .await?
    {
        Some(existing) => existing,
        None => {
            create!(Extension {
                mirror_id: options.mirror.id,
                extension_id: &inspected.id,
                name: &inspected.name,
                author: &inspected.author,
                description: inspected.description.clone(),
                license: inspected.license.clone(),
                keywords: Json(inspected.keywords.clone()),
                metadata: json!({ "cartoridge": inspected.cartoridge_preview }),
            })
            .await?
        }
    };

    if ExtensionRelease::query()
        .filter(ExtensionRelease::extension_id.eq(extension.id) & ExtensionRelease::version.eq(&inspected.version))
        .exists()
        .await?
    {
        return Err(IngestError::DuplicateVersion(inspected.version));
    }

    let archive_path = mirror_storage::archive_path(&options.mirror.slug, &inspected.id, &inspected.version)?;
    let cover_target = inspected
        .extracted_cover
        .as_ref()
        .map(|(ext, _)| mirror_storage::cover_path(&options.mirror.slug, &inspected.id, ext))
        .transpose()?;
    let icon_target = inspected
        .extracted_icon
        .as_ref()
        .map(|(ext, _)| mirror_storage::icon_path(&options.mirror.slug, &inspected.id, ext))
        .transpose()?;

    let disk = mirror_storage::disk()?;
    let mut written_paths: Vec<String> = Vec::new();

    let store_result: Result<ExtensionRelease, IngestError> = async {
        disk.put(&archive_path, zip_bytes.as_slice()).await?;
        written_paths.push(archive_path.clone());

        if let (Some(path), Some((_, bytes))) = (&cover_target, &inspected.extracted_cover) {
            disk.put(path, bytes.as_slice()).await?;
            written_paths.push(path.clone());
        }
        if let (Some(path), Some((_, bytes))) = (&icon_target, &inspected.extracted_icon) {
            disk.put(path, bytes.as_slice()).await?;
            written_paths.push(path.clone());
        }

        let release = create!(ExtensionRelease {
            extension_id: extension.id,
            version: &inspected.version,
            archive_path: &archive_path,
            sha256: &inspected.archive_sha256,
            size: inspected.archive_size,
            required_library_version: &inspected.required_library_version,
            required_app_version: &inspected.required_app_version,
            platforms: Json(Vec::<String>::new()),
            permissions: Json(inspected.permissions.clone()),
            signed: inspected.signature.is_some(),
            signer_fingerprint: inspected.signature.as_ref().map(|sig| sig.fingerprint.clone()),
            changelog: options.changelog.clone(),
            published_at: Some(laravel::now()),
        })
        .await?;

        update!(extension {
            name: &inspected.name,
            author: &inspected.author,
            description: inspected.description.clone(),
            license: inspected.license.clone(),
            keywords: Json(inspected.keywords.clone()),
            metadata: json!({ "cartoridge": inspected.cartoridge_preview }),
            cover_path: cover_target.clone().or_else(|| extension.cover_path.clone()),
            icon_path: icon_target.clone().or_else(|| extension.icon_path.clone()),
        })
        .await?;

        Ok(release)
    }
    .await;

    let release = match store_result {
        Ok(release) => release,
        Err(err) => {
            for path in written_paths {
                let _ = disk.delete(&path).await;
            }
            return Err(err);
        }
    };

    let target_id = release.id.to_string();
    audit::record(AuditEntry {
        actor: Some(options.actor),
        action: "release.published",
        target_type: Some("extension_release"),
        target_id: Some(&target_id),
        metadata: json!({
            "mirror_id": options.mirror.id,
            "extension_id": extension.extension_id,
            "version": release.version,
            "sha256": release.sha256,
            "signed": release.signed,
        }),
        ip_address: options.ip_address,
    })
    .await?;

    let _ = mirror_index::invalidate_mirror_cache(options.mirror.id).await;

    Ok(IngestedRelease {
        extension,
        release,
        generated_key,
    })
}

async fn resolve_or_generate_signing_key(
    mirror: &Mirror,
    extension: Option<&Extension>,
    actor: &User,
    ip_address: Option<IpAddr>,
) -> laravel::Result<(SigningKey, bool)> {
    if let Some(ext) = extension
        && let Some(key) = SigningKey::query()
            .filter(
                SigningKey::mirror_id.eq(mirror.id)
                    & SigningKey::extension_id.eq(ext.id)
                    & SigningKey::enabled.eq(true)
                    & SigningKey::encrypted_private_key.is_not_null(),
            )
            .first()
            .await?
    {
        return Ok((key, false));
    }

    if let Some(key) = SigningKey::query()
        .filter(
            SigningKey::mirror_id.eq(mirror.id)
                & SigningKey::extension_id.is_null()
                & SigningKey::enabled.eq(true)
                & SigningKey::encrypted_private_key.is_not_null(),
        )
        .first()
        .await?
    {
        return Ok((key, false));
    }

    let generated = signing::generate_keypair();
    let label = match extension {
        Some(ext) => format!("Auto key ({})", ext.extension_id),
        None => format!("Auto key ({})", mirror.slug),
    };
    let key = create!(SigningKey {
        mirror_id: mirror.id,
        extension_id: extension.map(|ext| ext.id),
        label: &label,
        public_key: &generated.public_key,
        encrypted_private_key: Some(generated.private_key_base64),
        fingerprint: &generated.fingerprint,
    })
    .await?;

    let target_id = key.id.to_string();
    audit::record(AuditEntry {
        actor: Some(actor),
        action: "signing_key.generated",
        target_type: Some("signing_key"),
        target_id: Some(&target_id),
        metadata: json!({
            "mirror_id": mirror.id,
            "fingerprint": key.fingerprint,
        }),
        ip_address,
    })
    .await?;

    Ok((key, true))
}
