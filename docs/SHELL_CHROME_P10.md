# Kabuk Chrome P10 (P9 merge sonrası)

**Öncelik:** ayarlar paneli kapatma / klavye UX.

| Faz | Konu | Durum |
|-----|------|--------|
| **S82** | Escape ile ayarları kapat (persist v39) | ✓ |
| **S83** | Escape ile tüm yan paneller (persist v39) | ✓ |
| **S84** | Yan panel Kapat düğmeleri (persist v39) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P9_MERGE.md](SHELL_CHROME_P9_MERGE.md).

## S82 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Escape açık paneli kapatır | `shell-chrome.js` |
| 2 | Klavye turu | `e2e/shell-keyboard-tour.spec.mjs` |
| 3 | persist değişmez (v39) | `s82_chrome_p10_settings_escape_dismiss` |
| 4 | `settings_escape_dismiss_stub` yasak | `verify-shell-chrome-p10-s82.mjs` |

```bash
cargo test -p lertiva-shell s82_
node scripts/verify-shell-chrome-p10-s82.mjs
```

## S83 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `dismissOpenChromeSidePanel` | `shell-chrome.js` |
| 2 | Geçmiş + site izinleri turu | `e2e/shell-keyboard-tour.spec.mjs` |
| 3 | persist değişmez (v39) | `s83_chrome_p10_side_panel_escape_dismiss` |
| 4 | `side_panel_escape_dismiss_stub` yasak | `verify-shell-chrome-p10-s83.mjs` |

```bash
cargo test -p lertiva-shell s83_
node scripts/verify-shell-chrome-p10-s83.mjs
```

## S84 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `#*-panel-close` üç panelde | `index.html` |
| 2 | Tıklama paneli kapatır | `shell-chrome.js` |
| 3 | EN/TR `shell-side-panel-close-label` | locales |
| 4 | Klavye turu | `e2e/shell-keyboard-tour.spec.mjs` |
| 5 | persist değişmez (v39) | `s84_chrome_p10_side_panel_close_buttons` |
| 6 | `side_panel_close_stub` yasak | `verify-shell-chrome-p10-s84.mjs` |

```bash
cargo test -p lertiva-shell s84_
node scripts/verify-shell-chrome-p10-s84.mjs
```
