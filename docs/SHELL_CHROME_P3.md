# Kabuk Chrome P3 (P2 merge sonrası)

**Öncelik:** klavye kısayolları ve indirme rafı paritesi.

| Faz | Konu | Durum |
|-----|------|--------|
| **S28** | Ctrl+J indirme rafı odağı (persist v19) | ✓ |
| **S29** | Tamamlanmış indirmeyi aç (persist v20) | ✓ |
| **S30** | İndirmeyi klasörde göster (persist v21) | ✓ |
| **S31** | İndirme yolunu kopyala (persist v22) | ✓ |
| **S32** | Ctrl+H geçmiş kısayolu ayarı (persist v23) | ✓ |
| **S33** | Tamamlanan indirmeleri raftan temizle (persist v24) | ✓ |
| **S34** | Başarısız indirmeleri raftan temizle (persist v25) | ✓ |
| **S35** | Ctrl+Shift+E site izinleri kısayolu (persist v26) | ✓ |
| **S36** | P3 merge kapısı + CI | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P2_MERGE.md](SHELL_CHROME_P2_MERGE.md).

## S28 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `downloads_shelf_keyboard_shortcut` | `shell_settings.rs` |
| 2 | Ctrl+J rafa odak; Ctrl+Shift+J indir | `main.js`, `shell-chrome.js` |
| 3 | persist v19 | `s28_downloads_shelf_shortcut_persist_v19` |
| 4 | Ayarlar paneli | `settings-downloads-shelf-shortcut` |
| 5 | `downloads_shelf_stub` yasak | `verify-shell-chrome-p3-s28.mjs` |

```bash
cargo test -p lertiva-shell s28_
node scripts/verify-shell-chrome-p3-s28.mjs
```

## S29 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `openable_download_path` | `lib.rs` |
| 2 | Tauri `shell_open_download` | `explorer-desktop` |
| 3 | persist v20 | `s29_openable_download_path_persist_v20` |
| 4 | Raf satırı tıklama / Enter | `shell-chrome.js` |
| 5 | `open_download_stub` yasak | `verify-shell-chrome-p3-s29.mjs` |

```bash
cargo test -p lertiva-shell s29_
node scripts/verify-shell-chrome-p3-s29.mjs
```

## S30 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `show_in_folder_download_path` | `lib.rs` |
| 2 | Tauri `shell_show_download_in_folder` | `explorer-desktop` |
| 3 | persist v21 | `s30_show_in_folder_download_path_persist_v21` |
| 4 | Raf 📁 + Shift+Enter | `shell-chrome.js` |
| 5 | `show_in_folder_stub` yasak | `verify-shell-chrome-p3-s30.mjs` |

```bash
cargo test -p lertiva-shell s30_
node scripts/verify-shell-chrome-p3-s30.mjs
```

## S31 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `copyable_download_path` | `lib.rs` |
| 2 | Tauri `shell_copyable_download_path` | `explorer-desktop` |
| 3 | persist v22 | `s31_copyable_download_path_persist_v22` |
| 4 | Raf ⎘ + Ctrl+Shift+C | `shell-chrome.js`, `main.js` |
| 5 | `copy_download_path_stub` yasak | `verify-shell-chrome-p3-s31.mjs` |

```bash
cargo test -p lertiva-shell s31_
node scripts/verify-shell-chrome-p3-s31.mjs
```

## S32 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `history_keyboard_shortcut` | `shell_settings.rs` |
| 2 | Ctrl+H + ayar kapalıyken yok say | `main.js`, `shell-chrome.js` |
| 3 | persist v23 | `s32_history_keyboard_shortcut_persist_v23` |
| 4 | Ayarlar paneli | `settings-history-keyboard-shortcut` |
| 5 | `history_keyboard_shortcut_stub` yasak | `verify-shell-chrome-p3-s32.mjs` |

```bash
cargo test -p lertiva-shell s32_
node scripts/verify-shell-chrome-p3-s32.mjs
```

## S33 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `clear_completed_downloads` | `lib.rs` |
| 2 | Tauri `shell_clear_completed_downloads` | `explorer-desktop` |
| 3 | persist v24 | `s33_clear_completed_downloads_persist_v24` |
| 4 | “Tamamlananları temizle” araç çubuğu | `index.html`, `shell-chrome.js` |
| 5 | `clear_completed_downloads_stub` yasak | `verify-shell-chrome-p3-s33.mjs` |

```bash
cargo test -p lertiva-shell s33_
node scripts/verify-shell-chrome-p3-s33.mjs
```

## S34 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `clear_failed_downloads` | `lib.rs` |
| 2 | Tauri `shell_clear_failed_downloads` | `explorer-desktop` |
| 3 | persist v25 | `s34_clear_failed_downloads_persist_v25` |
| 4 | “Başarısızları temizle” düğmesi | `index.html`, `shell-chrome.js` |
| 5 | `clear_failed_downloads_stub` yasak | `verify-shell-chrome-p3-s34.mjs` |

```bash
cargo test -p lertiva-shell s34_
node scripts/verify-shell-chrome-p3-s34.mjs
```

## S35 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `site_permissions_keyboard_shortcut` | `shell_settings.rs` |
| 2 | Ctrl+Shift+E + ayar | `main.js`, `shell-chrome.js` |
| 3 | persist v26 | `s35_site_permissions_keyboard_shortcut_persist_v26` |
| 4 | Ayarlar paneli | `settings-site-permissions-keyboard-shortcut` |
| 5 | `site_permissions_keyboard_shortcut_stub` yasak | `verify-shell-chrome-p3-s35.mjs` |

```bash
cargo test -p lertiva-shell s35_
node scripts/verify-shell-chrome-p3-s35.mjs
```

**Merge:** [SHELL_CHROME_P3_MERGE.md](SHELL_CHROME_P3_MERGE.md) · `node scripts/verify-shell-chrome-p3-merge.mjs`

## S36 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi + yığın | `SHELL_CHROME_P3_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p3-merge.mjs` |
| 3 | Rust kapı testi | `s36_chrome_p3_merge_docs_and_gate` |
| 4 | Deploy gate atıfı | `MERGE_DEPLOY_GATE.md` |
| 5 | `p3_merge_stub` yasak | `verify-shell-chrome-p3-s36.mjs` |

```bash
cargo test -p lertiva-shell s36_
node scripts/verify-shell-chrome-p3-s36.mjs
```
