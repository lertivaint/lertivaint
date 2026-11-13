# Kabuk Chrome P17 (P16 merge sonrası)

**Öncelik:** yan panel erişilebilir adlandırma (`aria-labelledby`).

| Faz | Konu | Durum |
|-----|------|--------|
| **S106** | Açık panel `aria-labelledby` → başlık id (persist v39) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P16_MERGE.md](SHELL_CHROME_P16_MERGE.md).

## S106 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `syncChromeSidePanelLabelledBy` + `CHROME_SIDE_PANEL_TITLE` | `shell-chrome.js` |
| 2 | Başlık span id’leri | `index.html` |
| 3 | Klavye turu (geçmiş) | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s106_chrome_p17_side_panel_labelledby` |
| 5 | `side_panel_labelledby_stub` yasak | `verify-shell-chrome-p17-s106.mjs` |

```bash
cargo test -p lertiva-shell s106_
node scripts/verify-shell-chrome-p17-s106.mjs
```
