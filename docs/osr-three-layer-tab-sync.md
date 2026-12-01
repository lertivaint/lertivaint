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
- `field_signoff_ready` / `field_signoff_failures` — sözleşme `mac-osr-tab-sync-signoff-v1` (`verify-mac-osr-tab-sync-signoff.mjs`)
- `paint_tick_hz_estimate` vs `live_frame_hz_estimate` — yüksek `live` tek başına FAIL değil (not olarak yazılır)
- `shell_runtime_diag` IPC — aynı alanlar + `osr_tab_field_signoff_ready`
- `NavigateView.viewport_tab_id` — UI stale `shell-navigate-rendered` reddi

## Mac doğrulama (P3 sign-off)

1. `bash scripts/mac-explorer-apply-local-build.sh`
2. Google OSR tık + iki sekme geçişi
3. `bash scripts/mac-explorer-osr-input-diagnose.sh` — bölüm 0 `SIGNOFF field_ready=PASS`
4. `shell_fix_wave` `0.0.160-fix-mac-osr-tab-signoff-7ba5`

## P4 günlük kapı

- `bash scripts/mac-explorer-osr-tab-field-signoff.sh` — repo rubric + sync json; PASS → `mac-osr-tab-sync-signoff.ok`
- `bash scripts/mac-explorer-intel-daily-ship-gate.sh` — yumuşak P4 (|| true); sıkı: `LERTIVAINT_OSR_TAB_SIGNOFF_STRICT=1`

## P5 operatör zinciri

- `bash scripts/mac-explorer-osr-daily-driver-signoff-chain.sh` — repo only (CI)
- Saha: `bash scripts/mac-explorer-osr-daily-driver-signoff-chain.sh --mac-field [--strict]`
- Sözleşme: `mac-osr-daily-driver-signoff-chain-v1`

## P6 program kapanış

- `bash scripts/mac-explorer-osr-program-signoff.sh` — `explorer-osr-daily-driver-signoff-last.json` (`field_completeness_percent: 100`)
- Zincir `--mac-field` P6 kaydını otomatik yazar; Intel paste raporunda **OSR tab sync** satırı
- Sözleşme: `mac-osr-program-signoff-v1`

## P7 CPF-0 ship-lock

- `bash scripts/cpf0-ship-lock-verify.sh` — repo kapılarına OSR tab-sync verify trio + `verify-mac-osr-ship-lock-integration.mjs` + `verify-cpf2-cpf3-tab-sync-bridge.mjs` (CPF-2/CPF-3 program köprüsü) + `verify-mac-osr-strict-three-layer-gate.mjs`
- `bash scripts/mac-explorer-osr-program-complete-smoke.sh` — CPF-2R-10 + P7 doğrulama
- Sözleşme: `mac-osr-ship-lock-p7-v1`

## P8 Intel field köprüsü

- `bash scripts/mac-explorer-intel-daily-ship-gate.sh` — `verify-mac-osr-intel-field-bridge.mjs` (repo) + yumuşak P4 saha
- `bash scripts/mac-explorer-cpf-intel-field-program-signoff-smoke.sh` — Intel program + P8 bridge
- `testdata/shell/cpf-intel-field-program-signoff-fixture.json` — `mac_osr_*` sözleşme alanları
- Sözleşme: `mac-osr-intel-field-bridge-p8-v1`

## P9 runtime probe

- `bash scripts/mac-explorer-runtime-probe.sh` — ikili `strings` ile OSR sözleşme işaretleri (P0–P8)
- `bash scripts/mac-explorer-osr-input-diagnose.sh` — repo `verify-mac-osr-runtime-probe.mjs`
- Sözleşme: `mac-osr-runtime-probe-p9-v1`

## P13 UI paint guard

- `renderMatchesActiveShellTab` — `paintOsrFromRender`, RAF fast path, cached SHM blit
- Aktif sekme: `lastShellChromeSnapshot` (`shellActiveTabId`)
- Sözleşme: `mac-osr-ui-paint-guard-p13-v1`

## P16 input ↔ CEF belge gecikmesi

- `osr_input` kabul sonrası tek `paint_tick` + `RenderView` ack içinde (UI çift IPC yok)
- `explorer-osr-last-input.json`: `post_input_paint_committed`, `cef_document_paint_lag_ms`
- Sign-off: kabul + `post_input_paint_committed=false` → `input_cef_paint_lag`
- `explorer-osr-tab-sync.json` sign-off: güncel `shell_fix_wave` **ve** `tab_id == active_tab_id` olan son input (sekme değişiminden kalan S4 race tıklaması P4’ü kilitlemez; ham diag dosyasında kalır)
- Sözleşme: `mac-osr-input-cef-lag-p16-v1`

## P15 çoklu pencere OSR yönlendirme

- `NavigateView.viewport_window_label` — UI stale global emit guard
- `emit_to(window_label, shell-navigate-rendered)` — yalnızca hedef WebView
- İkincil pencere `navigate` / `new_tab` / `close_tab` / `activate_tab` → CEF defer + window-scoped sync
- Sözleşme: `mac-osr-multi-window-p15-v1`

## P14 committed tab telemetrisi

- `OSR_RENDERER_COMMITTED_TAB_ID` — son başarılı CEF navigate/paint_tick commit
- `explorer-osr-tab-sync.json`: `committed_tab_id` ≠ her zaman `active_tab_id` kopyası
- `shell_osr_runtime_tab_sync`, runtime diag, `osr_input` snapshot — gerçek commit + aktif guard
- Sözleşme: `mac-osr-committed-tab-p14-v1`

## P11 aynı origin çok sekme

- Site child başına tek CEF belge — `RendererHost.site_cef_live_tab`
- `PaintTickNeedsNavigate` → sekme geçişinde önce navigate (yanlış SHM boyası yok)
- `active_tab_wants_cef_navigate` + `cef_displays_tab` PreferCachedRender ile hizalı
- Sözleşme: `mac-osr-same-site-tab-p11-v1`

## P23 günlük sürücü holistik dalga (#1393–#1395)

- Ship-lock: `verify-mac-osr-deferred-plan-queue.mjs`, `verify-mac-osr-renderer-mutex-scope.mjs`, `verify-mac-explorer-gui-osr-e2e-ci.mjs`, `verify-mac-osr-nav-ipc-recovery.mjs`
- Kapı: `verify-mac-osr-daily-driver-holistic-wave.mjs` (`cpf0-ship-lock-verify.sh`, `mac-explorer-intel-daily-ship-gate.sh`)
- Sözleşme: `mac-osr-daily-driver-holistic-wave-p23-v1`

## Mac pre-ship program kapanışı

- `bash scripts/mac-explorer-pre-ship-program-closure.sh` — `apply-local-build` + OSR repo program kapanışı
- Sözleşme: `mac-explorer-pre-ship-program-closure-v1`
- Tam üst kapı: `bash scripts/cpf0-ship-lock-verify.sh`

## OSR repo program kapanışı (cpf0 öncesi)

- `bash scripts/mac-explorer-osr-repo-program-closure.sh` — P17–P22 verify + CPF-2/CPF-3 köprü + `verify-shell-chrome-program-repo.mjs` + Mac `runtime-probe` / `quick-strings`
- Sözleşme: `mac-osr-repo-program-closure-v1`

## P22 holistik program kapanışı

- `bash scripts/mac-explorer-osr-holistic-program-complete.sh` — P21 repo zinciri
- CPF-2/CPF-3 program köprüsü: `verify-cpf2-cpf3-tab-sync-bridge.mjs` (P17 ile aynı sözleşmeler)
- Saha: `bash scripts/mac-explorer-osr-holistic-program-complete.sh --mac-field`
- Günlük Intel kapısı: `LERTIVAINT_OSR_THREE_LAYER_PROGRAM_STRICT=1` → `mac-explorer-osr-strict-three-layer-gate.sh`
- Sıkı repo kapısı: `verify-mac-osr-strict-three-layer-gate.mjs` + holistik verify + `verify-cpf2-cpf3-tab-sync-bridge.mjs`
- Sözleşme: `mac-osr-holistic-program-complete-p22-v1` · sıkı kapı: `mac-osr-strict-three-layer-gate-p22-v1`

## P21 program sign-off zinciri

- `bash scripts/mac-explorer-osr-program-signoff-chain.sh` — repo verify
- Saha: `bash scripts/mac-explorer-osr-program-signoff-chain.sh --mac-field` → P18 tur + Intel paste + stamp
- Stamp: `mac-osr-three-layer-program-signoff.ok` (P19 kaydı ile birlikte yazılır)
- Sıkı kapı: `LERTIVAINT_OSR_THREE_LAYER_PROGRAM_STRICT=1`
- Sözleşme: `mac-osr-program-signoff-chain-p21-v1`

## P20 Intel paste program köprüsü

- `bash scripts/mac-explorer-intel-paste-report.sh` — bölüm 3b **OSR three-layer** (P19 JSON)
- `bash scripts/mac-explorer-intel-daily-ship-gate.sh` — repo `verify-mac-osr-intel-paste-program-bridge.mjs`
- Sözleşme: `mac-osr-intel-paste-program-bridge-p20-v1`

## P19 saha program kaydı (P0–P18)

- `explorer-osr-three-layer-program-record-last.json` — P6 kaydı + P17/P18 sözleşmeleri
- `bash scripts/mac-explorer-osr-field-program-record.sh` — P18 `--mac-field` sonrası otomatik
- Saha turu: `bash scripts/mac-explorer-osr-three-layer-program-signoff.sh --mac-field`
- Sözleşme: `mac-osr-field-program-record-p19-v1`

## P18 holistik program sign-off (P0–P17)

- `bash scripts/mac-explorer-osr-three-layer-program-signoff.sh` — P10 repo zinciri + P17 kapıları
- Saha: `bash scripts/mac-explorer-osr-three-layer-program-signoff.sh --mac-field`
- Operatör diagnose: `mac-explorer-osr-input-diagnose.sh` repo `verify-mac-osr-three-layer-program-signoff.mjs` çalıştırır
- Sözleşme: `mac-osr-three-layer-program-signoff-p18-v1`

## P17 sekme program kapanışı (P11–P16)

- `bash scripts/mac-explorer-osr-tab-sync-program-complete.sh` — P11–P16 repo verify zinciri
- Saha: `bash scripts/mac-explorer-osr-tab-sync-program-complete.sh --mac-field`
- P10 smoke zinciri `verify-mac-osr-tab-sync-program-complete.mjs` + P11–P16 verify’ları çalıştırır
- CPF-2/CPF-3 program köprüsü: `verify-cpf2-cpf3-tab-sync-bridge.mjs` (`cpf2-osr-multi-tab-lvos-v1` ↔ `cpf3-fluidity-tab-sync-v1`)
- Sözleşme: `mac-osr-tab-sync-program-complete-p17-v1`

## P10 program kapanış (P0–P9)

- `bash scripts/mac-explorer-osr-daily-driver-program-complete.sh` — repo (smoke + tüm verify)
- CPF-2/CPF-3 program köprüsü: smoke sonrası `verify-cpf2-cpf3-tab-sync-bridge.mjs`
- Saha: `bash scripts/mac-explorer-osr-daily-driver-program-complete.sh --mac-field`
- `bash scripts/mac-explorer-osr-daily-driver-signoff-chain.sh --mac-field` içerik olarak aynı saha turu
- Sözleşme: `mac-osr-daily-driver-program-complete-v1`