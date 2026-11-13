# Kabuk Chrome P19 (P18 merge sonrası)

**Öncelik:** modal yan panel açıkken arka plan `inert`.

| Faz | Konu | Durum |
|-----|------|--------|
| **S112** | `syncChromeSidePanelInert` → `main` + entegrasyon aside (persist v39) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P18_MERGE.md](SHELL_CHROME_P18_MERGE.md).

## S112 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `syncChromeSidePanelInert` + hedefler | `shell-chrome.js` |
| 2 | `syncChromeSidePanelA11y` zinciri | aynı dosya |
| 3 | Klavye turu (geçmiş) | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s112_chrome_p19_side_panel_inert` |
| 5 | `side_panel_inert_stub` yasak | `verify-shell-chrome-p19-s112.mjs` |

```bash
cargo test -p lertiva-shell s112_
node scripts/verify-shell-chrome-p19-s112.mjs
```
