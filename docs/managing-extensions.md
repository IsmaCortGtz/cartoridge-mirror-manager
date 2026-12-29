# Managing Extensions

This guide explains how react-native-extended `.zip` extensions are packaged, signed, validated, and managed in the mirror console.

## Expected `.zip` Archive Layout

Every extension uploaded to RN-Extended Mirror Manager must be a valid `react-native-extended` Manifest v1 archive:

```text
my-game-map-1.2.0.zip
├── manifest.json       # Required (manifestVersion: 1 + metadata.rn-extended v1.0)
├── manifest.sig        # Optional (required if pre-signed)
├── assets/
│   ├── cover.png       # Optional cover image referenced in manifest
│   └── icon.png        # Optional icon image referenced in manifest
└── hooks/
    └── filter.wasm     # Optional WebAssembly hook
```

Every declared asset and optional `.wasm` hook must match the byte size and SHA-256 hash listed in `manifest.json`.

## Signing Options

RN-Extended Mirror Manager supports two Ed25519 signing workflows:

1. **Pre-signed `.zip` uploads (author-managed key)**
   Pack and sign locally with `@react-native-extended/cli` before uploading:

   ```sh
   rnx keygen --out ./author-key.json
   rnx pack --dir ./my-game-map --out ./dist/my-game-map.zip --key ./author-key.json
   rnx verify --zip ./dist/my-game-map.zip --app-version 1.0.0 --policy pinned --trusted-key "<BASE64_PUBKEY>"
   ```

2. **Server-side Ed25519 signing (mirror-managed key)**
   When enabled for a package/mirror, the server generates an Ed25519 keypair, encrypts the private key at rest with `APP_KEY` in SQLite, signs the archive manifest, and publishes the public key automatically in `repository.json`.

> [!WARNING]
> If you rely on server-side signing, back up `APP_KEY` securely. Losing `APP_KEY` makes the encrypted private signing keys unrecoverable.

## Server-Side Ingestion Checks

On every upload, the server enforces:

1. Rejects encrypted archives, symlinks, duplicate entries, path-traversal segments (`..`), and zip-bomb compression ratios.
2. Validates `manifest.json` and `metadata.rn-extended` against v1.0 rules.
3. Computes the exact archive byte length and lowercase SHA-256 digest.
4. Verifies `manifest.sig` (when present) and records the signer Ed25519 key fingerprint.
5. Extracts cover and icon images and stores all files safely inside Laravel Storage (`storage/app/mirror/`).
6. Rejects duplicate `(extension, version)` pairs and cleans up staged files on any failure.

## Release Lifecycle

| Action | Effect on `repository.json` | Effect on Stored `.zip` |
| --- | --- | --- |
| **Publish** | Visible in catalog; updates `latestVersion` by SemVer | Stored in Laravel Storage |
| **Unpublish** | Hidden from catalog | Kept on disk |
| **Deprecate** | Excluded from automatic latest-version selection | Still downloadable explicitly |
| **Delete** | Removed from catalog | Deleted from Laravel Storage + audit event recorded |

## Common Upload Troubleshooting

- **HTTP `413 Payload Too Large`**: Your reverse proxy rejected the upload before it reached the app. Increase `client_max_body_size` (for example `300M` in Nginx) to match or exceed the mirror's configured `max_archive_bytes`.
- **Duplicate version error**: Versions are immutable per extension. Bump `version` in `manifest.json` or delete the conflicting release first.
- **Invalid archive entry**: Ensure your zip tool does not include macOS `__MACOSX/` metadata, symlinks, or parent directory (`..`) paths.
