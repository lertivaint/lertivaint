# Kabuk Chrome P12 (P11 merge sonrası)

**Öncelik:** yan panel erişilebilirlik (ARIA).

| Faz | Konu | Durum |
|-----|------|--------|
| **S91** | Toggle `aria-expanded` + `aria-controls` (persist v39) | ✓ |
| **S92** | Tur: site izinleri + ayarlar `aria-expanded` (persist v39) | ✓ |
| **S93** | P12 merge kapısı | ✓ (bu dal) |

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

## S92 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Üç toggle `aria-controls` | `index.html` |
| 2 | Site izinleri `aria-expanded` turu | `e2e/shell-keyboard-tour.spec.mjs` |
| 3 | Ayarlar `aria-expanded` turu | aynı spec |
| 4 | persist değişmez (v39) | `s92_chrome_p12_side_panel_aria_tour_extend` |
| 5 | `side_panel_aria_tour_extend_stub` yasak | `verify-shell-chrome-p12-s92.mjs` |

```bash
cargo test -p lertiva-shell s92_
node scripts/verify-shell-chrome-p12-s92.mjs
```

**Merge:** [SHELL_CHROME_P12_MERGE.md](SHELL_CHROME_P12_MERGE.md) · `node scripts/verify-shell-chrome-p12-merge.mjs`

## S93 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi + yığın | `SHELL_CHROME_P12_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p12-merge.mjs` |
| 3 | Rust kapı testi | `s93_chrome_p12_merge_docs_and_gate` |
| 4 | Deploy gate atıfı | `MERGE_DEPLOY_GATE.md` |
| 5 | `p12_merge_stub` yasak | `verify-shell-chrome-p12-s93.mjs` |

```bash
cargo test -p lertiva-shell s93_
node scripts/verify-shell-chrome-p12-s93.mjs
```
