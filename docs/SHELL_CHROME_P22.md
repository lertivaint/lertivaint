# Kabuk Chrome P22 (P21 merge sonrası)

**Öncelik:** inert kapsamı — durum / hata bölgeleri.

| Faz | Konu | Durum |
|-----|------|--------|
| **S121** | `#nav-error` + `#render-status` inert (persist v39) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P21_MERGE.md](SHELL_CHROME_P21_MERGE.md).

## S121 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Genişletilmiş `CHROME_SIDE_PANEL_INERT_TARGETS` | `shell-chrome.js` |
| 2 | Klavye turu (geçmiş) | `e2e/shell-keyboard-tour.spec.mjs` |
| 3 | persist değişmez (v39) | `s121_chrome_p22_inert_status_regions` |
| 4 | `inert_status_stub` yasak | `verify-shell-chrome-p22-s121.mjs` |

```bash
cargo test -p lertiva-shell s121_
node scripts/verify-shell-chrome-p22-s121.mjs
```
