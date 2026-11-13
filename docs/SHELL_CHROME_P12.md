# Kabuk Chrome P12 (P11 merge sonrası)

**Öncelik:** yan panel erişilebilirlik (ARIA).

| Faz | Konu | Durum |
|-----|------|--------|
| **S91** | Toggle `aria-expanded` + `aria-controls` (persist v39) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P11_MERGE.md](SHELL_CHROME_P11_MERGE.md).

## S91 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `syncChromeSidePanelToggleExpanded` | `shell-chrome.js` |
| 2 | Üç toggle `aria-controls` | `index.html` |
| 3 | Açılış/kapanışta `aria-expanded` | `toggleSidePanel` |
| 4 | Klavye turu (geçmiş) | `e2e/shell-keyboard-tour.spec.mjs` |
| 5 | persist değişmez (v39) | `s91_chrome_p12_side_panel_aria_expanded` |
| 6 | `side_panel_aria_expanded_stub` yasak | `verify-shell-chrome-p12-s91.mjs` |

```bash
cargo test -p lertiva-shell s91_
node scripts/verify-shell-chrome-p12-s91.mjs
```
