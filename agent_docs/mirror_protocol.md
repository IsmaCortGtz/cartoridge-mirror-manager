# CartoRidge Mirror Protocol Contract

Normative wire contract verified against `../CartoRidge/node_modules/react-native-extended/dist/esm/repository.js` and `../CartoRidge/docs/schemas/cartoridge-repo-preview.v1.schema.json`.

## Strict `repository.json` Schema (`schemaVersion: 1`)

`react-native-extended`'s `validateRepositoryIndex` rejects **any unknown property** at every nesting level. Emit ONLY the exact keys listed below.

### Allowed Key Sets

| Level | Required Keys | Optional Keys |
| --- | --- | --- |
| Root (`RepositoryIndex`) | `schemaVersion` (`1`), `repository`, `extensions` | *(none)* |
| `repository` | `id`, `name` | `description`, `url`, `generatedAt`, `publicKeys` |
| `extensions[]` | `id`, `name`, `author`, `latestVersion`, `releases` | `description`, `license`, `keywords`, `iconUrl`, `metadata` |
| `releases[]` | `version`, `downloadUrl`, `sha256`, `size`, `requiredLibraryVersion`, `requiredAppVersion` | `platforms`, `permissions`, `signed`, `publishedAt`, `changelog`, `deprecated` |

### Field Validation Constraints

- `repository.id` & `extensions[].id`: match `^[a-z0-9]+([._-][a-z0-9]+)*$` (`extensions[].id` length >= 3).
- `repository.name`, `extensions[].name`, `extensions[].author`: non-empty strings, length <= 128.
- `repository.publicKeys[]`: unique 44-character base64 Ed25519 public keys matching `^[A-Za-z0-9+/]{43}=$`.
- `latestVersion` & `releases[].version`: valid SemVer strings.
- `downloadUrl`: absolute `http://` or `https://` URL.
- `sha256`: lowercase 64-character hex string matching `^[0-9a-f]{64}$`.
- `size`: positive integer equal to the exact archive byte length.
- `platforms[]`: subset of `["ios", "android", "web"]`.
- `permissions[]`: match `^[a-z][a-z0-9_-]*(\.[a-z][a-z0-9_-]*)*$`.

### CartoRidge Preview Metadata (`extensions[].metadata.cartoridge`)

Validated with `additionalProperties: false`:
- Required: `apiVersion` (`^(0|[1-9]\d*)\.(0|[1-9]\d*)$`)
- Optional: `coverUrl` (URI), `supportedLocales` (unique strings, len >= 2), `layerCount` (int >= 0), `poiCount` (int >= 0), `tags` (unique non-empty strings)

## Streaming Archive Downloads

`downloadReleaseArchive` in `react-native-extended` enforces:
1. `Content-Length` matches `release.size` (exceeding it aborts with `REPO_DOWNLOAD_LIMIT_EXCEEDED` `1505`).
2. Downloaded byte count equals `release.size` exactly.
3. Computed SHA-256 equals `release.sha256` exactly (mismatch aborts with `REPO_PACKAGE_HASH_MISMATCH` `1506`).

Responses for `.zip` endpoints MUST return:
- `Content-Type: application/zip`
- `Content-Length: <exact release.size>`
- `ETag: "<sha256>"`
- `X-Content-SHA256: <sha256>`
- `Cache-Control: public, max-age=31536000, immutable` (for immutable versioned archives)

## Server-Side `.zip` Ingestion Rules (Phase 3)

Before storing a release archive:
1. Enforce archive size, entry count, uncompressed size, and compression-ratio limits (anti-zip-bomb).
2. Reject encrypted entries, symlinks, duplicate paths, absolute paths, and `..` traversal segments.
3. Parse and validate `manifest.json` (`manifestVersion: 1`) and `metadata.cartoridge` v1.0.
4. Compute exact byte size and SHA-256 of the archive and verify every declared asset hash.
5. Verify optional `manifest.sig` Ed25519 signature when present and record the signer key fingerprint.
6. If server-side Ed25519 signing is selected for an unsigned package, securely generate (or reuse the package's) Ed25519 keypair, store the private key encrypted at rest with `APP_KEY`, write `manifest.sig` into the archive, recompute exact `size`/`sha256`, and publish the public key in `repository.publicKeys`.
7. Write archive and extracted cover/icon assets atomically to Laravel Storage; clean up staged files on failure.
