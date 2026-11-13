# Kabuk Chrome P20 (P19 merge sonrası)

**Öncelik:** yan panel Tab odak tuzağı.

| Faz | Konu | Durum |
|-----|------|--------|
| **S115** | `handleChromeSidePanelTabTrap` (persist v39) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P19_MERGE.md](SHELL_CHROME_P19_MERGE.md).

## S115 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tab tuzağı son / ilk odak | `shell-chrome.js` |
| 2 | `initChromeSidePanels` kaydı | aynı dosya |
| 3 | Klavye turu (geçmiş) | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s115_chrome_p20_side_panel_tab_trap` |
| 5 | `side_panel_tab_trap_stub` yasak | `verify-shell-chrome-p20-s115.mjs` |

```bash
cargo test -p lertiva-shell s115_
node scripts/verify-shell-chrome-p20-s115.mjs
```
