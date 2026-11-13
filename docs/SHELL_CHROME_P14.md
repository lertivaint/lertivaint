# Kabuk Chrome P14 (P13 merge sonrası)

**Öncelik:** yan panel ARIA senkron birleşimi.

| Faz | Konu | Durum |
|-----|------|--------|
| **S97** | `syncChromeSidePanelA11y` (persist v39) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P13_MERGE.md](SHELL_CHROME_P13_MERGE.md).

## S97 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `syncChromeSidePanelA11y` | `shell-chrome.js` |
| 2 | `toggleSidePanel` tek çağrı | aynı dosya |
| 3 | Klavye turu `sync_side_panel_a11y` | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s97_chrome_p14_side_panel_a11y_sync` |
| 5 | `side_panel_a11y_sync_stub` yasak | `verify-shell-chrome-p14-s97.mjs` |

```bash
cargo test -p lertiva-shell s97_
node scripts/verify-shell-chrome-p14-s97.mjs
```
