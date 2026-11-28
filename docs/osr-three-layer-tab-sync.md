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

## Mac doğrulama

`scripts/mac-explorer-apply-local-build.sh` ile dalı derleyin; `scripts/mac-explorer-osr-input-diagnose.sh` çıktısında `shell_fix_wave` güncel dal etiketini göstermeli.