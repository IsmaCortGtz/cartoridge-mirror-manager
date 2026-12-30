# Mirror Protocol

RN-Extended Mirror Manager serves extension catalogs and `.zip` packages compatible with **react-native-extended** and **`react-native-extended` Repository Index v1**.

## Endpoints

| Endpoint | Purpose |
| --- | --- |
| `GET /mirror/repository.json` | Default mirror catalog (`RepositoryIndex`, `schemaVersion: 1`) |
| `GET /mirror/{slug}/repository.json` | Channel/mirror-specific catalog |
| `GET /mirror/packages/{extension}/{version}.zip` | Default mirror `.zip` archive download |
| `GET /mirror/{slug}/packages/{extension}/{version}.zip` | Channel/mirror `.zip` archive download |
| `GET /mirror/assets/{extension}/cover` | Default mirror extracted extension cover image |
| `GET /mirror/{slug}/assets/{extension}/cover` | Channel/mirror extracted extension cover image |
| `GET /mirror/assets/{extension}/icon` | Default mirror extracted extension icon image |
| `GET /mirror/{slug}/assets/{extension}/icon` | Channel/mirror extracted extension icon image |

Mirror routes are stateless and do not set session cookies or require CSRF tokens.

## Access Modes (Public vs Private Token)

Each mirror can be configured individually in the admin console:

- **Public** (`public`): Anyone can read `repository.json` and download packages. Responses emit `Cache-Control: public, max-age=60` so CDNs or Nginx sidecars can cache safely.
- **Token-protected** (`token`): Requires a valid mirror read token supplied via `Authorization: Bearer <token>`. Responses emit `Cache-Control: private, no-store` so caches never store private catalogs or archives.

## Example `repository.json` Payload (`schemaVersion: 1`)

`react-native-extended` rejects any unknown property in `repository.json`. Below is a minimal valid example:

```json
{
  "schemaVersion": 1,
  "repository": {
    "id": "rn-extended-official",
    "name": "react-native-extended Official Mirror",
    "description": "Self-hosted interactive map extensions",
    "url": "https://mirror.example.com/mirror/repository.json",
    "generatedAt": "2026-12-28T18:00:00Z",
    "publicKeys": [
      "MCowBQYDK2VwAyEAexampleBase64Ed25519PubKey1234="
    ]
  },
  "extensions": [
    {
      "id": "example.game-map",
      "name": "Example Game Map",
      "author": "Community",
      "latestVersion": "1.2.0",
      "description": "Interactive world map extension",
      "license": "GPL-3.0-only",
      "iconUrl": "https://mirror.example.com/mirror/assets/example.game-map/icon",
      "releases": [
        {
          "version": "1.2.0",
          "downloadUrl": "https://mirror.example.com/mirror/packages/example.game-map/1.2.0.zip",
          "sha256": "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
          "size": 1048576,
          "requiredLibraryVersion": ">=1.0.0",
          "requiredAppVersion": ">=1.0.0",
          "signed": true,
          "publishedAt": "2026-12-28T17:45:00Z",
          "deprecated": false
        }
      ]
    }
  ]
}
```

## App Version Compatibility & Multi-Mirror Strategy

### Client-Side Compatibility Filtering

The mirror server is stateless and does not filter `repository.json` by app version. Instead, it serves the full catalog for the requested mirror, and `react-native-extended` evaluates each entry in `releases[]` on the client side using:

- `requiredAppVersion` (SemVer range for the host app)
- `requiredLibraryVersion` (SemVer range for `react-native-extended`)
- `platforms` (`ios`, `android`, `web`)

### Shared Mirror vs. Separate Mirrors

- **Same mirror (compatible app versions):** For backward-compatible releases (for example, `1.0` → `1.1` → `1.2`), a single mirror is sufficient. Per-release `requiredAppVersion` and `requiredLibraryVersion` constraints let each client select a compatible release.
- **Separate mirrors (breaking extension API changes):** When a new major app version introduces incompatible internal extension APIs (for example, app `1.0` vs. `2.0`), use separate named mirrors such as:
  - `/mirror/v1/repository.json`
  - `/mirror/v2/repository.json`

  Although `releases[]` entries with different `requiredAppVersion` ranges can technically coexist in one catalog, `extensions[].latestVersion` and `extensions[].metadata.cartoridge.apiVersion` are declared once per extension rather than per release. Separating mirrors isolates `latestVersion`, `apiVersion`, signing keys, and eventual deprecation of older API lines without impacting newer clients.

### Hardcoded Official Mirror URLs

If a client app ships a hardcoded, non-editable official mirror URL:

1. Point it to a **versioned mirror slug** (for example, `https://mirror.example.com/mirror/v1/repository.json`) rather than relying solely on the default `/mirror/repository.json`.
2. When a breaking extension API change ships in a new app version (for example, `2.0`), configure the new app build to use the new mirror slug (`https://mirror.example.com/mirror/v2/repository.json`).
3. **Keep the previous mirror online** (for example, `/mirror/v1/repository.json`) so existing `1.x` installations continue to resolve catalogs, verify signatures, and download compatible packages uninterrupted.

## Integrity & Signature Guarantees

- **Exact byte size & SHA-256**: Archive download responses include `Content-Length` matching `release.size`, `ETag`, and `X-Content-SHA256` matching `release.sha256`.
- **Ed25519 trust**: Mirror managers can publish trusted author public keys (pre-signed uploads) and/or server-managed public keys in `repository.publicKeys` so react-native-extended can apply `pinned` or `tofu` verification policies.
- **Cache friendliness**: Public catalogs use `Cache-Control: public, max-age=60` and are invalidated on release changes; private token mirrors use `private, no-store`.

## Verifying with `curl`

```sh
# Public default mirror
curl -fsS https://mirror.example.com/mirror/repository.json | jq .

# Named channel mirror
curl -fsS https://mirror.example.com/mirror/nightly/repository.json | jq '.repository'

# Token-protected mirror
curl -fsS \
  -H "Authorization: Bearer YOUR_MIRROR_TOKEN" \
  https://mirror.example.com/mirror/private-channel/repository.json | jq '.extensions | length'

# Inspect archive integrity headers
curl -sI https://mirror.example.com/mirror/packages/example.game-map/1.2.0.zip
```

## Connecting react-native-extended

Add your mirror's `repository.json` URL in react-native-extended under **Extensions -> Repositories**:

```text
# Standard HTTPS
https://mirror.example.com/mirror/repository.json

# Custom port HTTPS
https://mirror.example.com:8443/mirror/repository.json

# Named channel
https://mirror.example.com/mirror/beta/repository.json
```
