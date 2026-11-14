# Kabuk Chrome P15 (P14 merge sonrası)

**Öncelik:** yan panel ARIA başlangıç durumu.

| Faz | Konu | Durum |
|-----|------|--------|
| **S100** | `initChromeSidePanelA11y` (persist v39) | ✓ |
| **S101** | Tur: üç toggle/panel başlangıç ARIA (persist v39) | ✓ |
| **S102** | P15 merge kapısı | ✓ (bu dal) |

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

**Merge:** [SHELL_CHROME_P15_MERGE.md](SHELL_CHROME_P15_MERGE.md) · `node scripts/verify-shell-chrome-p15-merge.mjs`

## S102 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi + yığın | `SHELL_CHROME_P15_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p15-merge.mjs` |
| 3 | Rust kapı testi | `s102_chrome_p15_merge_docs_and_gate` |
| 4 | Deploy gate atıfı | `MERGE_DEPLOY_GATE.md` |
| 5 | `p15_merge_stub` yasak | `verify-shell-chrome-p15-s102.mjs` |

```bash
cargo test -p lertiva-shell s102_
node scripts/verify-shell-chrome-p15-s102.mjs
```
