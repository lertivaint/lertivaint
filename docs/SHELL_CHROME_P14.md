# Kabuk Chrome P14 (P13 merge sonrası)

**Öncelik:** yan panel ARIA senkron birleşimi.

| Faz | Konu | Durum |
|-----|------|--------|
| **S97** | `syncChromeSidePanelA11y` (persist v39) | ✓ |
| **S98** | Tur: site izinleri + ayarlar a11y senkronu (persist v39) | ✓ |
| **S99** | P14 merge kapısı | ✓ (bu dal) |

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

## S98 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `syncChromeSidePanelA11y` | `shell-chrome.js` |
| 2 | Site izinleri turu | `e2e/shell-keyboard-tour.spec.mjs` |
| 3 | Ayarlar açılış + Escape turu | aynı spec |
| 4 | persist değişmez (v39) | `s98_chrome_p14_a11y_sync_tour_extend` |
| 5 | `a11y_sync_tour_extend_stub` yasak | `verify-shell-chrome-p14-s98.mjs` |

```bash
cargo test -p lertiva-shell s98_
node scripts/verify-shell-chrome-p14-s98.mjs
```

**Merge:** [SHELL_CHROME_P14_MERGE.md](SHELL_CHROME_P14_MERGE.md) · `node scripts/verify-shell-chrome-p14-merge.mjs`

## S99 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi + yığın | `SHELL_CHROME_P14_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p14-merge.mjs` |
| 3 | Rust kapı testi | `s99_chrome_p14_merge_docs_and_gate` |
| 4 | Deploy gate atıfı | `MERGE_DEPLOY_GATE.md` |
| 5 | `p14_merge_stub` yasak | `verify-shell-chrome-p14-s99.mjs` |

```bash
cargo test -p lertiva-shell s99_
node scripts/verify-shell-chrome-p14-s99.mjs
```
