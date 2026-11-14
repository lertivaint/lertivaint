# Kabuk Chrome P18 (P17 merge sonrası)

**Öncelik:** yan panel `aria-describedby` (kısa yardım metni).

| Faz | Konu | Durum |
|-----|------|--------|
| **S109** | Açık panel `aria-describedby` + gizli açıklama (persist v39) | ✓ |
| **S110** | Tur: üç panel describedby geçişleri | ✓ |
| **S111** | P18 merge kapısı | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P17_MERGE.md](SHELL_CHROME_P17_MERGE.md).

## S109 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `syncChromeSidePanelDescribedBy` + `CHROME_SIDE_PANEL_DESC` | `shell-chrome.js` |
| 2 | `#*-panel-desc` + i18n | `index.html`, `locales/*.ftl` |
| 3 | Klavye turu (geçmiş) | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s109_chrome_p18_side_panel_describedby` |
| 5 | `side_panel_describedby_stub` yasak | `verify-shell-chrome-p18-s109.mjs` |

```bash
cargo test -p lertiva-shell s109_
node scripts/verify-shell-chrome-p18-s109.mjs
```

## S110 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Başlangıç üç panel `aria-describedby` yok | `shell-keyboard-tour.spec.mjs` |
| 2 | Site izinleri + ayarlar açık describedby | aynı dosya |
| 3 | persist değişmez (v39) | `s110_chrome_p18_describedby_tour` |
| 4 | `describedby_tour_stub` yasak | `verify-shell-chrome-p18-s110.mjs` |

```bash
cargo test -p lertiva-shell s110_
node scripts/verify-shell-chrome-p18-s110.mjs
```

## S111 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi + yığın | `SHELL_CHROME_P18_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p18-merge.mjs` |
| 3 | Rust kapı testi | `s111_chrome_p18_merge_docs_and_gate` |
| 4 | Deploy gate atıfı | `MERGE_DEPLOY_GATE.md` |
| 5 | `p18_merge_stub` yasak | `verify-shell-chrome-p18-s111.mjs` |

```bash
cargo test -p lertiva-shell s111_
node scripts/verify-shell-chrome-p18-s111.mjs
```
