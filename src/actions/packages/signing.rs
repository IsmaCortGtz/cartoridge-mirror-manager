use base64::Engine as _;
use base64::engine::general_purpose::STANDARD;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use rand_core::OsRng;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Cursor, Read, Write};
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::actions::packages::PackageError;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ManifestSignature {
    pub version: u32,
    pub algorithm: String,
    pub public_key: String,
    pub signature: String,
}

#[derive(Clone, Debug)]
pub struct GeneratedKeypair {
    pub public_key: String,
    pub private_key_base64: String,
    pub fingerprint: String,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VerifiedSignature {
    pub public_key: String,
    pub fingerprint: String,
}

pub fn generate_keypair() -> GeneratedKeypair {
    let signing_key = SigningKey::generate(&mut OsRng);
    let verifying_key = signing_key.verifying_key();
    let public_bytes = verifying_key.to_bytes();
    let private_bytes = signing_key.to_bytes();

    GeneratedKeypair {
        public_key: STANDARD.encode(public_bytes),
        private_key_base64: STANDARD.encode(private_bytes),
        fingerprint: sha256_hex(&public_bytes),
    }
}

pub fn compute_fingerprint(public_key_base64: &str) -> Result<String, PackageError> {
    let bytes = STANDARD
        .decode(public_key_base64.trim())
        .map_err(|err| PackageError::InvalidSignature(format!("invalid base64 public key: {err}")))?;
    if bytes.len() != 32 {
        return Err(PackageError::InvalidSignature(format!(
            "expected 32-byte Ed25519 public key, got {} bytes",
            bytes.len()
        )));
    }
    Ok(sha256_hex(&bytes))
}

pub fn verify_manifest_signature(manifest_bytes: &[u8], sig_bytes: &[u8]) -> Result<VerifiedSignature, PackageError> {
    let envelope: ManifestSignature = serde_json::from_slice(sig_bytes)
        .map_err(|err| PackageError::InvalidSignature(format!("invalid manifest.sig JSON: {err}")))?;

    if envelope.version != 1 {
        return Err(PackageError::InvalidSignature(format!(
            "unsupported manifest.sig version {}",
            envelope.version
        )));
    }
    if envelope.algorithm != "ed25519" {
        return Err(PackageError::InvalidSignature(format!(
            "unsupported signature algorithm '{}'",
            envelope.algorithm
        )));
    }

    let pub_bytes = STANDARD
        .decode(envelope.public_key.trim())
        .map_err(|err| PackageError::InvalidSignature(format!("invalid publicKey base64: {err}")))?;
    let pub_array: [u8; 32] = pub_bytes
        .try_into()
        .map_err(|_| PackageError::InvalidSignature("publicKey must be 32 bytes".to_owned()))?;
    let verifying_key = VerifyingKey::from_bytes(&pub_array)
        .map_err(|err| PackageError::InvalidSignature(format!("invalid Ed25519 publicKey: {err}")))?;

    let sig_raw = STANDARD
        .decode(envelope.signature.trim())
        .map_err(|err| PackageError::InvalidSignature(format!("invalid signature base64: {err}")))?;
    let sig_array: [u8; 64] = sig_raw
        .try_into()
        .map_err(|_| PackageError::InvalidSignature("signature must be 64 bytes".to_owned()))?;
    let signature = Signature::from_bytes(&sig_array);

    verifying_key
        .verify(manifest_bytes, &signature)
        .map_err(|_| PackageError::InvalidSignature("Ed25519 signature verification failed".to_owned()))?;

    Ok(VerifiedSignature {
        public_key: envelope.public_key.trim().to_owned(),
        fingerprint: sha256_hex(&pub_array),
    })
}

pub fn sign_manifest_bytes(
    manifest_bytes: &[u8],
    private_key_base64: &str,
) -> Result<(Vec<u8>, VerifiedSignature), PackageError> {
    let secret_bytes = STANDARD
        .decode(private_key_base64.trim())
        .map_err(|err| PackageError::InvalidSignature(format!("invalid private key base64: {err}")))?;
    let secret_array: [u8; 32] = secret_bytes
        .try_into()
        .map_err(|_| PackageError::InvalidSignature("private key must be 32 bytes".to_owned()))?;

    let signing_key = SigningKey::from_bytes(&secret_array);
    let verifying_key = signing_key.verifying_key();
    let pub_bytes = verifying_key.to_bytes();
    let signature = signing_key.sign(manifest_bytes);

    let public_key = STANDARD.encode(pub_bytes);
    let envelope = ManifestSignature {
        version: 1,
        algorithm: "ed25519".to_owned(),
        public_key: public_key.clone(),
        signature: STANDARD.encode(signature.to_bytes()),
    };

    let sig_json = serde_json::to_vec_pretty(&envelope)
        .map_err(|err| PackageError::InvalidSignature(format!("failed to encode manifest.sig: {err}")))?;

    Ok((
        sig_json,
        VerifiedSignature {
            public_key,
            fingerprint: sha256_hex(&pub_bytes),
        },
    ))
}

pub fn embed_signature_in_zip(zip_bytes: &[u8], sig_bytes: &[u8]) -> Result<Vec<u8>, PackageError> {
    let mut reader =
        ZipArchive::new(Cursor::new(zip_bytes)).map_err(|err| PackageError::InvalidArchive(err.to_string()))?;
    let mut out = Cursor::new(Vec::with_capacity(zip_bytes.len() + sig_bytes.len() + 128));

    {
        let mut writer = ZipWriter::new(&mut out);

        for index in 0..reader.len() {
            let mut entry = reader
                .by_index(index)
                .map_err(|err| PackageError::InvalidArchive(err.to_string()))?;
            let name = entry.name().to_owned();
            if name == "manifest.sig" {
                continue;
            }
            if entry.is_dir() {
                continue;
            }

            let mut buf = Vec::with_capacity(entry.size() as usize);
            entry
                .read_to_end(&mut buf)
                .map_err(|err| PackageError::InvalidArchive(err.to_string()))?;

            let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
            writer
                .start_file(&name, options)
                .map_err(|err| PackageError::InvalidArchive(err.to_string()))?;
            writer
                .write_all(&buf)
                .map_err(|err| PackageError::InvalidArchive(err.to_string()))?;
        }

        let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
        writer
            .start_file("manifest.sig", options)
            .map_err(|err| PackageError::InvalidArchive(err.to_string()))?;
        writer
            .write_all(sig_bytes)
            .map_err(|err| PackageError::InvalidArchive(err.to_string()))?;

        writer
            .finish()
            .map_err(|err| PackageError::InvalidArchive(err.to_string()))?;
    }

    Ok(out.into_inner())
}

pub(crate) fn sha256_hex(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut hex = String::with_capacity(64);
    for byte in digest {
        use std::fmt::Write as _;
        let _ = write!(hex, "{byte:02x}");
    }
    hex
}
