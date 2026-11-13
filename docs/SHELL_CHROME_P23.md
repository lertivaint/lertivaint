# Kabuk Chrome P23 (P22 merge sonrası)

**Öncelik:** açık yan panel kök bayrağı (`data-chrome-side-panel-open`).

| Faz | Konu | Durum |
|-----|------|--------|
| **S124** | `syncChromeSidePanelOpenFlag` (persist v39) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P22_MERGE.md](SHELL_CHROME_P22_MERGE.md).

## S124 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `syncChromeSidePanelOpenFlag` | `shell-chrome.js` |
| 2 | Klavye turu (geçmiş) | `e2e/shell-keyboard-tour.spec.mjs` |
| 3 | persist değişmez (v39) | `s124_chrome_p23_side_panel_open_flag` |
| 4 | `side_panel_open_flag_stub` yasak | `verify-shell-chrome-p23-s124.mjs` |

```bash
cargo test -p lertiva-shell s124_
node scripts/verify-shell-chrome-p23-s124.mjs
```
