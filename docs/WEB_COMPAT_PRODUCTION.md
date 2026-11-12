# Web uyumluluk üretim (E9)

CEF motoru üzerinden hedeflenen **smoke fixture** kataloğu ve release blocker tanımı.

## Fixture kataloğu

- Dosya: `testdata/web-compat/fixtures.json` (N ≥ 20)
- Her giriş: `id`, `url`, `tier` (`public` | `internal`), isteğe bağlı `notes`
- `https://` / `http://` ve `lertiva://` şemaları desteklenir

## Smoke (CI)

```bash
node scripts/verify-e9-web-compat.mjs
```

Workflow: `.github/workflows/web-compat.yml` (PR + `main`). WPT tam koşusu **ağır job** olarak bilinçli olarak kapsam dışı; alt küme = fixture + `cargo test web_compat`.

## Release blocker

Aşağıdakiler **stable tag** ve `LERTIVAINT_RELEASE_CHANNEL=stable` öncesi kırmızı sayılır:

1. `verify-e9-web-compat.mjs` veya `web-compat` workflow hatası
2. Fixture kataloğunda parse/şema ihlali veya sayı &lt; 20
3. CEF profil `osr-e2e` staging smoke kırılması (bkz. `docs/CEF_PRODUCTION.md`)

Operatör onayı:

```bash
export LERTIVAINT_WEB_COMPAT_STRICT=1
export LERTIVAINT_WEB_COMPAT_RELEASE_BLOCKER_ACK=1
```

Gate: `lertiva_core::web_compat::evaluate_web_compat_production_gate()`.
