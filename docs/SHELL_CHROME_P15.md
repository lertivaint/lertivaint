# Kabuk Chrome P15 (P14 merge sonrası)

**Öncelik:** yan panel ARIA başlangıç durumu.

| Faz | Konu | Durum |
|-----|------|--------|
| **S100** | `initChromeSidePanelA11y` (persist v39) | ✓ |
| **S101** | Tur: üç toggle/panel başlangıç ARIA (persist v39) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P14_MERGE.md](SHELL_CHROME_P14_MERGE.md).

## S100 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `initChromeSidePanelA11y` | `shell-chrome.js` |
| 2 | `initChromeSidePanels` sonunda çağrı | aynı dosya |
| 3 | Tur başlangıcı `init_side_panel_a11y` | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s100_chrome_p15_side_panel_a11y_init` |
| 5 | `side_panel_a11y_init_stub` yasak | `verify-shell-chrome-p15-s100.mjs` |

```bash
cargo test -p lertiva-shell s100_
node scripts/verify-shell-chrome-p15-s100.mjs
```

## S101 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `initChromeSidePanelA11y` | `shell-chrome.js` |
| 2 | Üç toggle `aria-expanded=false` turu | `e2e/shell-keyboard-tour.spec.mjs` |
| 3 | Üç panel `aria-hidden=true` turu | aynı spec |
| 4 | persist değişmez (v39) | `s101_chrome_p15_startup_aria_tour` |
| 5 | `startup_aria_tour_stub` yasak | `verify-shell-chrome-p15-s101.mjs` |

```bash
cargo test -p lertiva-shell s101_
node scripts/verify-shell-chrome-p15-s101.mjs
```
