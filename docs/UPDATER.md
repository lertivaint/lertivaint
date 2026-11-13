# Tauri auto-updater (Faz 5 spike)

## Davranış

- `tauri-plugin-updater` kayıtlı; manifest URL: GitHub Release **`updater.json`**.
- Runtime kontrol **kapalı** varsayılan; `LERTIVAINT_UPDATER=1` ile `check_for_update` komutu çalışır.
- `bundle.active: false` — güncelleme yalnızca unsigned binary URL’leri için iskelet; imzalı bundle sonra (ADR-033).

## Manifest üretimi

Tag release’inde:

```bash
TAG=v0.0.2 node scripts/render-updater-manifest.mjs "$TAG" > updater.json
```

Release workflow `updater.json`’ı asset olarak ekler (placeholder imza).

## Anahtarlar

- Repo: `apps/explorer-desktop/updater.pubkey` (dev minisign **public**).
- `tauri.conf.json` `plugins.updater.pubkey` bu dosyadan **base64** ile senkron (UD4.2):

```bash
node scripts/sync-tauri-updater-pubkey.mjs
node scripts/verify-updater-config.mjs
```

- Forge secret (ileride): `UPDATER_SIGNING_PRIVATE_KEY` — üretim imzaları.

## Ortam

| Değişken | Açıklama |
|----------|----------|
| `LERTIVAINT_UPDATER` | `1` / `true` → `check_for_update` izinli |
| `LERTIVAINT_UPDATER_ENDPOINT` | Opsiyonel ek endpoint (yalnızca `updater_config` çıktısında) |

## Referans

- [ADR-034](adr/034-tauri-updater-spike.md)
- [Tauri updater plugin](https://v2.tauri.app/plugin/updater/)
