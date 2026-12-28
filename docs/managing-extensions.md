# Managing Extensions

This guide explains how CartoRidge `.zip` extensions are packaged, validated, and managed once Phases 3 and 6 are complete.

## Packaging Requirements

Every extension uploaded to CartoRidge Mirror Manager must be a valid `react-native-extended` Manifest v1 archive containing:

- `manifest.json` (`manifestVersion: 1`) with `metadata.cartoridge` v1.0 fields (`apiVersion`, `game`, `i18n`, `dataSource`, `layers`, `categories`).
- Every declared asset and optional `.wasm` hook with matching byte size and SHA-256 hash.
- Optional `manifest.sig` Ed25519 signature generated with `@react-native-extended/cli`:

```sh
rnx keygen --out ./author-key.json
rnx pack --dir ./my-game-map --out ./dist/my-game-map.zip --key ./author-key.json
rnx verify --zip ./dist/my-game-map.zip --app-version 1.0.0 --policy pinned --trusted-key "<BASE64_PUBKEY>"
```

## Server-Side Ingestion Checks

When uploading a new release, the server will:

1. Reject encrypted archives, symlinks, duplicate entries, path-traversal segments (`..`), and zip-bomb compression ratios.
2. Validate `manifest.json` and `metadata.cartoridge` against v1.0 rules.
3. Compute the exact archive byte length and lowercase SHA-256 digest.
4. Verify `manifest.sig` (when present) and record the signer Ed25519 key fingerprint.
5. Extract cover and icon images and store all files safely inside Laravel Storage.
6. Reject duplicate `(extension, version)` pairs and clean up staged files on any failure.

## Release Lifecycle

- **Publish**: Makes the release visible in `repository.json` and updates `latestVersion` according to SemVer ordering.
- **Deprecate**: Keeps the historical download available if requested explicitly while excluding it from automatic latest-version selection in CartoRidge.
- **Delete**: Removes the release entry and garbage-collects its stored archive from Laravel Storage, recording an immutable audit event.
