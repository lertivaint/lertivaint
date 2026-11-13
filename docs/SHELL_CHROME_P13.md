# Kabuk Chrome P13 (P12 merge sonrası)

**Öncelik:** yan panel erişilebilirlik (`aria-hidden`).

| Faz | Konu | Durum |
|-----|------|--------|
| **S94** | Panel `aria-hidden` senkronu (persist v39) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P12_MERGE.md](SHELL_CHROME_P12_MERGE.md).

## S94 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `syncChromeSidePanelAriaHidden` | `shell-chrome.js` |
| 2 | Başlangıç `aria-hidden="true"` | `index.html` |
| 3 | Klavye turu (geçmiş + site izinleri) | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s94_chrome_p13_side_panel_aria_hidden` |
| 5 | `side_panel_aria_hidden_stub` yasak | `verify-shell-chrome-p13-s94.mjs` |

```bash
cargo test -p lertiva-shell s94_
node scripts/verify-shell-chrome-p13-s94.mjs
```
