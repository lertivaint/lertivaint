# Kabuk Chrome P10 (P9 merge sonrası)

**Öncelik:** ayarlar paneli kapatma / klavye UX.

| Faz | Konu | Durum |
|-----|------|--------|
| **S82** | Escape ile ayarları kapat (persist v39) | ✓ (bu dal) |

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
