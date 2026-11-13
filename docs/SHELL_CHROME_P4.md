# Kabuk Chrome P4 (P3 merge sonrası)

**Öncelik:** indirme rafı tamamlama + kısayol paritesi.

| Faz | Konu | Durum |
|-----|------|--------|
| **S37** | Bekleyen indirmeleri raftan temizle (persist v27) | ✓ |
| **S38** | Başarısız indirmeyi yeniden dene (persist v28) | ✓ |
| **S39** | Tüm indirmeleri raftan temizle (persist v29) | ✓ |
| **S40** | Ctrl+, ayarlar kısayolu (persist v30) | ✓ |
| **S41** | Başarısız satır Enter/Space yeniden dene (persist v31) | ✓ |
| **S42** | P4 merge kapısı (persist v31) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P3_MERGE.md](SHELL_CHROME_P3_MERGE.md).

## S37 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `clear_pending_downloads` | `lib.rs` |
| 2 | Tauri `shell_clear_pending_downloads` | `explorer-desktop` |
| 3 | persist v27 | `s37_clear_pending_downloads_persist_v27` |
| 4 | “Bekleyenleri temizle” düğmesi | `index.html`, `shell-chrome.js` |
| 5 | `clear_pending_downloads_stub` yasak | `verify-shell-chrome-p4-s37.mjs` |

```bash
cargo test -p lertiva-shell s37_
node scripts/verify-shell-chrome-p4-s37.mjs
```

## S38 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `retry_failed_download` | `lib.rs` |
| 2 | Tauri `shell_retry_download` | `explorer-desktop` |
| 3 | persist v28 | `s38_retry_failed_download_persist_v28` |
| 4 | Raf satırı ↻ | `shell-chrome.js` |
| 5 | `retry_download_stub` yasak | `verify-shell-chrome-p4-s38.mjs` |

```bash
cargo test -p lertiva-shell s38_
node scripts/verify-shell-chrome-p4-s38.mjs
```

## S39 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `clear_all_downloads` | `lib.rs` |
| 2 | Tauri `shell_clear_all_downloads` | `explorer-desktop` |
| 3 | persist v29 | `s39_clear_all_downloads_persist_v29` |
| 4 | “Tümünü temizle” düğmesi | `index.html`, `shell-chrome.js` |
| 5 | `clear_all_downloads_stub` yasak | `verify-shell-chrome-p4-s39.mjs` |

```bash
cargo test -p lertiva-shell s39_
node scripts/verify-shell-chrome-p4-s39.mjs
```

## S40 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `shell_settings_keyboard_shortcut` | `shell_settings.rs` |
| 2 | Ctrl+, + ayar | `main.js`, `shell-chrome.js` |
| 3 | persist v30 | `s40_shell_settings_keyboard_shortcut_persist_v30` |
| 4 | Ayarlar paneli | `settings-shell-settings-keyboard-shortcut` |
| 5 | `shell_settings_keyboard_shortcut_stub` yasak | `verify-shell-chrome-p4-s40.mjs` |

```bash
cargo test -p lertiva-shell s40_
node scripts/verify-shell-chrome-p4-s40.mjs
```

## S41 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `download_failed_enter_retries` | `shell_settings.rs` |
| 2 | Enter/Space + ayar kapalıyken yok say | `shell-chrome.js` |
| 3 | persist v31 | `s41_download_failed_enter_retries_persist_v31` |
| 4 | Ayarlar paneli | `settings-download-failed-enter-retries` |
| 5 | `download_failed_enter_retries_stub` yasak | `verify-shell-chrome-p4-s41.mjs` |

```bash
cargo test -p lertiva-shell s41_
node scripts/verify-shell-chrome-p4-s41.mjs
```

**Merge:** [SHELL_CHROME_P4_MERGE.md](SHELL_CHROME_P4_MERGE.md) · `node scripts/verify-shell-chrome-p4-merge.mjs`

## S42 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi + yığın | `SHELL_CHROME_P4_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p4-merge.mjs` |
| 3 | Rust kapı testi | `s42_chrome_p4_merge_docs_and_gate` |
| 4 | Deploy gate atıfı | `MERGE_DEPLOY_GATE.md` |
| 5 | `p4_merge_stub` yasak | `verify-shell-chrome-p4-s42.mjs` |

```bash
cargo test -p lertiva-shell s42_
node scripts/verify-shell-chrome-p4-s42.mjs
```
