# Kabuk günlük sürücü operatör checklist (CPF-4R-0)

**Dalga:** `0.0.80-cpf4r0-shell-daily`  
**Kontrat:** `cpf4r0-daily-v1`  
**IPC:** `shell_chrome_parity_status` → `daily_driver_mac_ready` (stamp veya `LERTIVAINT_SHELL_DAILY_SMOKE_OK`)

## Otomatik kapı (Mac)

```bash
./scripts/mac-sync-main-for-vitrin.sh
bash scripts/mac-explorer-shell-daily-driver-smoke.sh "/Applications/Lertivaint Explorer.app"
```

Başarılı smoke: `~/Library/Application Support/lertivaint/shell-daily-smoke.ok` içeriği `cpf4r0-daily-v1`.

## Golden akışlar (8)

| # | Kimlik | Operatör adımı | Geçti |
|---|--------|---------------|-------|
| 1 | `ntp` | Yeni sekme / `PRODUCT_NEWTAB_HOME` dolu dashboard | ✓ (Mac golden URL + `verify-cpf4r0-golden-eight.mjs`) |
| 2 | `nav_https` | `https://example.com/` içerik alanında render | ✓ (bundled renderer smoke) |
| 3 | `tab_new_close` | Cmd+T yeni sekme, Cmd+W kapat, en az 2 sekme strip | ✓ (`verify-cpf4r2-tabs.mjs` + golden-eight) |
| 4 | `persist_reload` | Uygulama yeniden başlat → sekmeler/URL geri; `data-cpf4r3-session-event-restore=restore-boot-v1` | ✓ (W17 roundtrip) |
| 4b | `session_telemetry` | Kill sonrası boot: `event-crash=crash-prior-dirty-v1`; normal çıkış: `event-flush=flush-clean-v1` (`verify-cpf4r3-session.mjs`) | ✓ (W17 roundtrip) |
| 4c | `persist_kill_restore` | Kill→restore: `session-kill-restore-smoke.mjs` + Mac stamp `cpf4-session-kill-restore-v1`; HTML `data-cpf4-shell-chrome-session-advanced-parity-percent=100` | ✓ (W17 smoke) |
| 5 | `omnibox_nav` | Omnibox’a URL yaz, Enter, highlight düzenleme | ✓ (`verify-cpf4r1-omnibox.mjs` + live search stamp) |
| 5b | `search_provider` | Ayarlar → arama motoru Bing/DDG; omnibox veya NTP araması `bing.com/search` veya DDG; overflow’da **gelir: kapalı** | ✓ (`verify-search-provider-f5.mjs` + `verify-search-provider-surface-parity.mjs`) |
| 6 | `history_back_forward` | Geri / ileri (toolbar veya Alt+←/→) | ✓ (bundled nav smoke) |
| 7 | `download_shelf` | İndirme başlat → raf görünür, iptal veya aç | ✓ (`verify-cpf4-download-shelf.mjs`) |
| 8 | `multi_window` | Menü veya ⌘⇧N ikinci pencere; `data-cpf4r6-secondary-persist-isolated-ready=1`; ikincide Cmd+T yeni sekme, kapat/yeniden aç → `windows/<label>/shell-state.json` ayrı | ✓ (kontrat: `verify-cpf4r6-windows.mjs`; Mac resmoke: `LERTIVAINT_SHELL_MULTI_WINDOW_SMOKE_OK=cpf4r6-resmoke-v1` → `shell-multi-window-golden.ok` + golden-eight %100) |

## Rubrik (reel % kalibrasyon)

Her madde 0–10; ortalama ×10 = kabuk reel günlük sürücü yüzdesi (CPF-4R-0 hedefi ≥74).

### CPF-4R-5 UI rubriği (dmg günlük sürücü, hedef ≥74)

| Boyut | Operatör kontrolü | `data-cpf4r5-*` |
|-------|-------------------|-----------------|
| Sekme kapat hover | Pasif sekmede × gizli, hover’da görünür | `tab-close-hover-ready=1` |
| Aktif sekme yüzeyi | Aktif sekme `elevated-v1` | `active-tab-surface-ready=1` |
| Omnibox odak | Odakta URL path seçilir | `omnibox-focus-select-ready=1` |
| Yan panel scrim | Ayarlar açıkken scrim + tıkla kapat | `side-panel-scrim-ready=1` |
| Toolbar yoğunluk | `compact-v1` token | `toolbar-compact-ready=1` |

HTML `data-cpf4r5-daily-rubric-percent` ≥ 74; Mac smoke: `LERTIVAINT_SHELL_CPF4R5_RUBRIC_OK=cpf4r5-rubric-v1`.

## Golden 8 otomasyon (W22)

```bash
node scripts/verify-cpf4r0-golden-eight.mjs
node scripts/cpf4-shell-core-four-mac-signoff.mjs   # Mac: persist + omnibox + sekme + VO turu
```

Linux CI: fixture `golden_eight_automation_percent` = **88** (7/8 akış). Mac **8/8**: günlük smoke + `shell-multi-window-golden.ok` (`cpf4r6-resmoke-v1`) sonra `shell-golden-eight.ok` → **100** ve HTML `data-cpf4r0-golden-eight-percent`.

## CI

```bash
node scripts/verify-cpf4r0-shell-mac-daily.mjs
node scripts/verify-cpf4r0-golden-eight.mjs
```

Linux CI: kontrat + test; Mac smoke operatör / Mac runner.