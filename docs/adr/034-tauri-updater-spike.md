# ADR-034: Tauri updater spike

## Durum

Kabul — opt-in runtime; unsigned bundle.

## Karar

1. `tauri-plugin-updater` + `plugins.updater` (`updater.pubkey`, GitHub `updater.json` URL).
2. `updater_config` / `check_for_update` Tauri komutları; kontrol yalnızca `LERTIVAINT_UPDATER=1`.
3. `render-updater-manifest.mjs` + release publish’te `updater.json` asset.

## Sonraki

`createUpdaterArtifacts: true`, signtool imzalı installer, otomatik arka plan kontrolü.
