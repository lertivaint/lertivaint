# OSR üç katman — sekme / viewport eşlemesi

Explorer macOS günlük sürücüde üç süreç katmanı vardır:

1. **Shell (Rust + WebView UI)** — sekme listesi, omnibox, `TabRenderMeta` per `tab_id`.
2. **Site child (CEF / `lertiva-renderer`)** — origin başına süreç; OSR SHM yolu `tab-<id>-…`.
3. **UI canvas** — SHM blit / RAF; `applyNavigateView` yalnızca aktif sekmenin meta’sını boyar.

## Kurallar

- Renderer commit’leri `set_tab_render_meta(tab_id, …)` ile yazılır; arka plan navigate aktif sekmenin meta’sını ezmez.
- `shell-navigate-rendered` yalnızca commit anında aktif `tab_id` ile eşleşirse emit edilir (aksi halde `explorer_trace` skip).
- UI: `navigateViewMatchesActiveShell` + `osrShmMatchesActiveTab` stale boyamayı reddeder.
- Sekme geçişi: `PreferCachedRender` + `paint_tick` resync; tam `ForceNavigate` yalnızca önbellek yoksa veya omnibox URL değişiminde.

## Runtime diag

- `~/Library/Application Support/lertivaint/explorer-osr-tab-sync.json` — `osr_tab_sync_line` (active, commit, shm, input)
- `shell_runtime_diag` IPC — aynı alanlar (`osr_tab_sync_line`, `osr_shm_matches_active_tab`, …)
- `NavigateView.viewport_tab_id` — UI stale `shell-navigate-rendered` reddi

## Mac doğrulama

`scripts/mac-explorer-apply-local-build.sh` ile dalı derleyin; `scripts/mac-explorer-osr-input-diagnose.sh` bölüm 0 ve `shell_fix_wave` `0.0.159-fix-mac-osr-input-live-host-7ba5` olmalı.