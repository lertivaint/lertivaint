# Kabuk ürün %100 — faz planı (Chrome günlük sürücü)

**Referans:** Chrome/Firefox günlük sürücü alt kümesi (`docs/SHELL_COMPETITOR_PARITY.md`).  
**Ölçüm:** aşağıdaki fazlar tamamlanınca gerçek kullanıcı yüzdesi; B2/C2 verify yeşili tek başına yeterli değil.

| Faz | Konu | Hedef % (kabuk) | Durum |
|-----|------|-----------------|-------|
| **S0** | Bu belge + verify kapıları | — | ✓ |
| **S1** | Yer imleri (gerçek çubuk, sil/yeniden ad) | ~75% | ✓ |
| **S2** | Oturum restore (persist v2, zoom/history) | ~65% | ✓ |
| **S3** | Sayfada bul (CEF/renderer) | ~78% | ✓ |
| **S4** | Zoom → renderer | ~82% | ✓ |
| **S5** | Sekme grupları | ~88% | ✓ |
| **S6** | İndirmeler | ~92% | ✓ |
| **S7** | Omnibox geçmiş / öneri | ~95% | ✓ |
| **S8** | Sekme ergonomisi (pin, drag) | ~98% | ✓ |
| **S9** | Playwright klavye turu (B2.1) | ~100% | ✓ |
| **S10** | Stub temizlik + D100 belge güncelleme | kilit | ✓ |

## Yasak (S1 sonrası)

- `bookmark_bar_stub_status` veya sabit Example/MDN/Arc yer imi listesi
- Çubukta gösterilen liste ≠ `ShellState::bookmarks`

Kabuk ürün fazları **S0–S10** tamamlandı; D100 ayrımı: [SHELL_PRODUCT_D100.md](SHELL_PRODUCT_D100.md).  
**`main` merge:** [SHELL_PRODUCT_MERGE.md](SHELL_PRODUCT_MERGE.md) · `node scripts/verify-shell-product-merge.mjs`  
**Chrome P0 (S12+):** [SHELL_CHROME_P0.md](SHELL_CHROME_P0.md)

## S10 kabul kriterleri

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `docs/SHELL_PRODUCT_D100.md` — ürün vs D100 stub ayrımı | `verify-shell-product-s10.mjs` |
| 2 | Yasak chrome stub adları `lertiva-shell` içinde yok | aynı script |
| 3 | S1–S10 tablosu tamam | `SHELL_PRODUCT_100.md` |
| 4 | `s10_product_d100_doc_and_no_chrome_stubs` | `cargo test -p lertiva-shell s10_` |
| 5 | B2 kapısı S10’u çağırır | `verify-b2-shell-e2e.mjs` sonu |

```bash
node scripts/verify-shell-product-s10.mjs
node scripts/verify-b2-shell-e2e.mjs
```

## S9 kabul kriterleri

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Playwright spec `S9 B2.1 keyboard-only chrome tour` | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | Statik UI sunucusu + Tauri mock (`__keyboardTourInvokeLog`) | `serve-explorer-ui.mjs` |
| 3 | Kapı: Ctrl+L, Ctrl+F, Ctrl+R, geri/ileri, skip link, nav düğmesi | aynı spec |
| 4 | `run-shell-keyboard-tour.mjs` verify-b2 içinde | `verify-b2-shell-e2e.mjs` |
| 5 | `s9_b21_playwright_keyboard_tour_assets` | `cargo test -p lertiva-shell s9_` |

```bash
node scripts/run-shell-keyboard-tour.mjs
node scripts/verify-b2-shell-e2e.mjs
```

## S8 kabul kriterleri

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `shell-state.json` sürüm **6+**; `pinned` sekme alanı (güncel **7**, S12) | `s8_pin_and_reorder_persist` |
| 2 | Pin: sabitlenen sekmeler şeridin başında | `tab_strip::partition_pinned_first` |
| 3 | Sürükle-bırak sıra; pin / normal sınırı | `s8_reorder_respects_pin_boundary` |
| 4 | Tauri `shell_toggle_pin_tab`, `shell_reorder_tab`; Ctrl+Shift+P | desktop |
| 5 | `tab_pin_stub` / `tab_drag_stub` yasak | `verify-b2-shell-e2e.mjs` |

```bash
cargo test -p lertiva-shell s8_
node scripts/verify-b2-shell-e2e.mjs
```

## S7 kabul kriterleri

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `shell-state.json` sürüm **5**; v1–v4 yüklenir | `s7_omnibox_history_navigate_suggest_and_persist` |
| 2 | Navigasyon omnibox geçmişine yazılır; başlık güncellenir | aynı |
| 3 | `omnibox_suggestions` — geçmiş + yer imi eşleşmesi | `s7_*` |
| 4 | Tauri `shell_omnibox_suggestions`; typedown UI | `main.js` / `shell-chrome.js` |
| 5 | `omnibox_suggest_stub` / `omnibox_history_stub` yasak | `verify-b2-shell-e2e.mjs` |

```bash
cargo test -p lertiva-shell s7_
node scripts/verify-b2-shell-e2e.mjs
```

## S6 kabul kriterleri

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `shell-state.json` sürüm **4**; v1–v3 yüklenir | `s6_download_queue_persist_and_shelf` |
| 2 | İndirme kuyruğu + raf (`download_shelf_status`); persist roundtrip | aynı |
| 3 | Tauri: `shell_download_active_tab` (HTTP → disk), `shell_remove_download` | `apps/explorer-desktop` |
| 4 | Ctrl+J / indirme rafı UI | `shell-chrome.js` + `index.html` |
| 5 | `download_shelf_stub` / `push_download_stub` yasak | `verify-b2-shell-e2e.mjs` |

```bash
cargo test -p lertiva-shell s6_
node scripts/verify-b2-shell-e2e.mjs
```

## S5 kabul kriterleri

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `shell-state.json` sürüm **3**; v1/v2 yüklenir | `s5_tab_group_create_persist` |
| 2 | Grup oluştur / daralt / ungroup; sekme çubuğu filtresi | `s5_tab_group_*` |
| 3 | Yeni sekme aktif gruba miras alır | aynı test |
| 4 | `active_tab_group_stub` yasak | `verify-b2-shell-e2e.mjs` |

```bash
cargo test -p lertiva-shell s5_
node scripts/verify-b2-shell-e2e.mjs
```

## S4 kabul kriterleri

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `SetZoomLevel` / `ZoomLevelAck` IPC; commit’te `zoom_factor` | `cargo test -p lertiva-renderer s4_` |
| 2 | `RendererHost::set_zoom_tab`; navigate öncesi zoom push | `cargo test -p lertiva-bridge s4_` |
| 3 | `shell_set_zoom` / Ctrl+± / sıfırla; persist v2 | `s4_shell_zoom_adjust_and_persist` |
| 4 | Mock paint mantıksal çözünürlüğü ölçekler (CEF sonra) | `s4_set_zoom_in_memory_scales_frame` |

```bash
cargo test -p lertiva-shell s4_
cargo test -p lertiva-bridge s4_
node scripts/verify-b2-shell-e2e.mjs
```

## S3 kabul kriterleri

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `FindInPage` / `FindInPageResult` IPC (mock belge metni; CEF sonraki) | `cargo test -p lertiva-renderer s3_` |
| 2 | `RendererHost::find_in_page_tab` + `shell_find_in_page` Tauri | `apps/explorer-desktop` |
| 3 | Ctrl+F bul çubuğu; eşleşme sayacı | `shell-chrome.js` + manuel |
| 4 | `find_in_page_stub` yasak | `verify-b2-shell-e2e.mjs` |

```bash
cargo test -p lertiva-shell s3_
cargo test -p lertiva-bridge s3_
node scripts/verify-b2-shell-e2e.mjs
```

## S2 kabul kriterleri

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `shell-state.json` sürüm **2**; v1 dosyaları yüklenir | `s2_persist_v1_migrates` |
| 2 | Sekme başına geri/ileri yığını + zoom diskte kalır | `s2_session_nav_history_and_zoom_persist` |
| 3 | Atomic write (`*.json.tmp` → rename) | `persist_if_enabled` |
| 4 | Startup `load_persisted_or_default` + `shell_session_restore_snapshot` IPC | Tauri + desktop boot |

```bash
cargo test -p lertiva-shell s2_
```

## S1 kabul kriterleri

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `bookmark_bar_status()` yalnızca `bookmarks` vektörünü yansıtır | `cargo test -p lertiva-shell s1_bookmark` |
| 2 | `remove_bookmark` / `rename_bookmark` persist ile roundtrip | aynı |
| 3 | UI: çubukta sil (×), Shift+tık ile yeniden adlandır | manuel + `verify-b2-shell-e2e.mjs` |
| 4 | Tauri: `shell_remove_bookmark`, `shell_rename_bookmark` | `apps/explorer-desktop` invoke |

```bash
cargo test -p lertiva-shell s1_bookmark
node scripts/verify-b2-shell-e2e.mjs
```

İlişkili: [SHELL_UX_100.md](SHELL_UX_100.md) · [SHELL_COMPETITOR_PARITY.md](SHELL_COMPETITOR_PARITY.md)
