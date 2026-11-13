# Kabuk Chrome P11 (P10 merge sonrası)

**Öncelik:** yan panel klavye / odak UX.

| Faz | Konu | Durum |
|-----|------|--------|
| **S87** | Panel açılınca Kapat düğmesine odak (persist v39) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P10_MERGE.md](SHELL_CHROME_P10_MERGE.md).

## S87 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `focusChromeSidePanelClose` | `shell-chrome.js` |
| 2 | Açılışta `.chrome-side-panel-close` odaklanır | `toggleSidePanel` |
| 3 | Klavye turu (geçmiş paneli) | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s87_chrome_p11_side_panel_open_focus_close` |
| 5 | `side_panel_open_focus_close_stub` yasak | `verify-shell-chrome-p11-s87.mjs` |

```bash
cargo test -p lertiva-shell s87_
node scripts/verify-shell-chrome-p11-s87.mjs
```
