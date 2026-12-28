# Mirror Protocol

CartoRidge Mirror Manager serves extension catalogs and `.zip` packages compatible with **CartoRidge** (`../CartoRidge`) and **`react-native-extended` Repository Index v1**.

## Planned Endpoints (Phase 4)

| Endpoint | Purpose |
| --- | --- |
| `GET /mirror/repository.json` | Default mirror catalog (`RepositoryIndex`, `schemaVersion: 1`) |
| `GET /mirror/{slug}/repository.json` | Channel/mirror-specific catalog *(pending confirmation of `Q-002`)* |
| `GET /mirror/.../packages/{extension}/{version}.zip` | Immutable streaming `.zip` archive download |
| `GET /mirror/.../assets/{extension}/cover` | Extracted extension cover image |
| `GET /mirror/.../assets/{extension}/icon` | Extracted extension icon image |

Mirror routes are stateless and do not set session cookies or require CSRF tokens.

## Strict Catalog Schema (`schemaVersion: 1`)

`react-native-extended` rejects any unknown property in `repository.json`. Each index includes:

- **`repository`**: `id`, `name`, and optional `description`, `url`, `generatedAt`, `publicKeys` (44-char base64 Ed25519 keys).
- **`extensions[]`**: `id`, `name`, `author`, `latestVersion`, `releases[]`, and optional `description`, `license`, `keywords`, `iconUrl`, `metadata.cartoridge`.
- **`releases[]`**: `version`, `downloadUrl`, `sha256` (lowercase 64-char hex), `size` (exact bytes), `requiredLibraryVersion`, `requiredAppVersion`, and optional `platforms`, `permissions`, `signed`, `publishedAt`, `changelog`, `deprecated`.

## Integrity & Signature Guarantees

- **Exact byte size & SHA-256**: Archive download responses include `Content-Length` matching `release.size`, `ETag`, and `X-Content-SHA256` matching `release.sha256`.
- **Ed25519 trust**: Mirror managers can publish trusted author public keys in `repository.publicKeys` so CartoRidge can apply `pinned` or `tofu` verification policies.
- **Immutable caching**: Versioned `.zip` archives are served with immutable cache headers while `repository.json` is invalidated immediately when releases change.

## Connecting CartoRidge

Add your mirror's `repository.json` URL in CartoRidge under **Extensions -> Repositories**:

```text
https://mirror.example.com/mirror/repository.json
```
