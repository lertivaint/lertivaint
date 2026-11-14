# Kabuk Chrome P5 (P4 merge sonrası)

**Öncelik:** kısayol ayarlanabilirliği ve klavye paritesi.

| Faz | Konu | Durum |
|-----|------|--------|
| **S43** | Ctrl+Shift+J “sayfayı indir” kısayolu ayarı (persist v32) | ✓ |
| **S44** | Ctrl+F sayfada bul kısayolu ayarı (persist v33) | ✓ |
| **S45** | Ctrl+L omnibox kısayolu ayarı (persist v34) | ✓ |
| **S46** | Ctrl+R yenile kısayolu ayarı (persist v35) | ✓ |
| **S47** | Ctrl+W sekme kapat kısayolu ayarı (persist v36) | ✓ |
| **S48** | Ctrl+←/→ geçmiş gezinme kısayolu (persist v37) | ✓ |
| **S49** | Ctrl++/−/0 yakınlaştırma kısayolu (persist v38) | ✓ |
| **S50** | Ctrl+Shift+T/P/G sekme kısayolları (persist v39) | ✓ |
| **S51** | P5 merge kapısı (persist v39) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P4_MERGE.md](SHELL_CHROME_P4_MERGE.md).

## S43 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `active_download_keyboard_shortcut` | `shell_settings.rs` |
| 2 | Ctrl+Shift+J + ayar kapalıyken yok say | `main.js` |
| 3 | persist v32 | `s43_active_download_keyboard_shortcut_persist_v32` |
| 4 | Ayarlar paneli | `settings-active-download-shortcut` |
| 5 | `active_download_keyboard_shortcut_stub` yasak | `verify-shell-chrome-p5-s43.mjs` |

```bash
cargo test -p lertiva-shell s43_
node scripts/verify-shell-chrome-p5-s43.mjs
```

## S44 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `find_in_page_keyboard_shortcut` | `shell_settings.rs` |
| 2 | Ctrl+F + ayar kapalıyken yok say | `shell-chrome.js` (`initShellChrome`) |
| 3 | persist v33 | `s44_find_in_page_keyboard_shortcut_persist_v33` |
| 4 | Ayarlar paneli | `settings-find-in-page-shortcut` |
| 5 | `find_in_page_keyboard_shortcut_stub` yasak | `verify-shell-chrome-p5-s44.mjs` |

```bash
cargo test -p lertiva-shell s44_
node scripts/verify-shell-chrome-p5-s44.mjs
```

## S45 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `omnibox_keyboard_shortcut` | `shell_settings.rs` |
| 2 | Ctrl+L + ayar kapalıyken yok say | `shell-chrome.js` (`initShellChrome`) |
| 3 | persist v34 | `s45_omnibox_keyboard_shortcut_persist_v34` |
| 4 | Ayarlar paneli | `settings-omnibox-shortcut` |
| 5 | `omnibox_keyboard_shortcut_stub` yasak | `verify-shell-chrome-p5-s45.mjs` |

```bash
cargo test -p lertiva-shell s45_
node scripts/verify-shell-chrome-p5-s45.mjs
```

## S46 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `refresh_keyboard_shortcut` | `shell_settings.rs` |
| 2 | Ctrl+R + ayar kapalıyken yok say | `shell-chrome.js` (`initShellChrome`) |
| 3 | persist v35 | `s46_refresh_keyboard_shortcut_persist_v35` |
| 4 | Ayarlar paneli | `settings-refresh-shortcut` |
| 5 | `refresh_keyboard_shortcut_stub` yasak | `verify-shell-chrome-p5-s46.mjs` |

```bash
cargo test -p lertiva-shell s46_
node scripts/verify-shell-chrome-p5-s46.mjs
```

## S47 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `close_tab_keyboard_shortcut` | `shell_settings.rs` |
| 2 | Ctrl+W + ayar kapalıyken yok say | `shell-chrome.js` (`initShellChrome`) |
| 3 | persist v36 | `s47_close_tab_keyboard_shortcut_persist_v36` |
| 4 | Ayarlar paneli | `settings-close-tab-shortcut` |
| 5 | `close_tab_keyboard_shortcut_stub` yasak | `verify-shell-chrome-p5-s47.mjs` |

```bash
cargo test -p lertiva-shell s47_
node scripts/verify-shell-chrome-p5-s47.mjs
```

## S48 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `history_navigation_keyboard_shortcut` | `shell_settings.rs` |
| 2 | Ctrl+←/→ + ayar kapalıyken yok say | `shell-chrome.js` (`initShellChrome`) |
| 3 | persist v37 | `s48_history_navigation_keyboard_shortcut_persist_v37` |
| 4 | Ayarlar paneli | `settings-history-navigation-shortcut` |
| 5 | `history_navigation_keyboard_shortcut_stub` yasak | `verify-shell-chrome-p5-s48.mjs` |

```bash
cargo test -p lertiva-shell s48_
node scripts/verify-shell-chrome-p5-s48.mjs
```

## S49 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `zoom_keyboard_shortcut` | `shell_settings.rs` |
| 2 | Ctrl++/−/0 + ayar kapalıyken yok say | `shell-chrome.js` (`initShellChrome`) |
| 3 | persist v38 | `s49_zoom_keyboard_shortcut_persist_v38` |
| 4 | Ayarlar paneli | `settings-zoom-shortcut` |
| 5 | `zoom_keyboard_shortcut_stub` yasak | `verify-shell-chrome-p5-s49.mjs` |

```bash
cargo test -p lertiva-shell s49_
node scripts/verify-shell-chrome-p5-s49.mjs
```

## S50 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `tab_shift_chord_keyboard_shortcut` | `shell_settings.rs` |
| 2 | Ctrl+Shift+T/P/G + ayar kapalıyken yok say | `main.js` |
| 3 | persist v39 | `s50_tab_shift_chord_keyboard_shortcut_persist_v39` |
| 4 | Ayarlar paneli | `settings-tab-shift-chord-shortcut` |
| 5 | `tab_shift_chord_keyboard_shortcut_stub` yasak | `verify-shell-chrome-p5-s50.mjs` |

```bash
cargo test -p lertiva-shell s50_
node scripts/verify-shell-chrome-p5-s50.mjs
```

**Merge:** [SHELL_CHROME_P5_MERGE.md](SHELL_CHROME_P5_MERGE.md) · `node scripts/verify-shell-chrome-p5-merge.mjs`

## S51 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi + yığın | `SHELL_CHROME_P5_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p5-merge.mjs` |
| 3 | Rust kapı testi | `s51_chrome_p5_merge_docs_and_gate` |
| 4 | Deploy gate atıfı | `MERGE_DEPLOY_GATE.md` |
| 5 | `p5_merge_stub` yasak | `verify-shell-chrome-p5-s51.mjs` |

```bash
cargo test -p lertiva-shell s51_
node scripts/verify-shell-chrome-p5-s51.mjs
```
