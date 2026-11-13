# Kabuk Chrome P24 (P23 merge sonrası)

**Öncelik:** inert kapsamı — sayfa içi arama çubuğu (`#find-bar`).

| Faz | Konu | Durum |
|-----|------|--------|
| **S127** | `#find-bar` inert (persist v39) | ✓ |
| **S128** | Tur: find-bar inert üç panelde | ✓ |
| **S129** | P24 merge kapısı | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P23_MERGE.md](SHELL_CHROME_P23_MERGE.md).

## S127 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Genişletilmiş `CHROME_SIDE_PANEL_INERT_TARGETS` | `shell-chrome.js` |
| 2 | Klavye turu (geçmiş) | `e2e/shell-keyboard-tour.spec.mjs` |
| 3 | persist değişmez (v39) | `s127_chrome_p24_inert_find_bar` |
| 4 | `inert_find_bar_stub` yasak | `verify-shell-chrome-p24-s127.mjs` |

```bash
cargo test -p lertiva-shell s127_
node scripts/verify-shell-chrome-p24-s127.mjs
```

## S128 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Başlangıç + site/ayarlar find-bar inert | `shell-keyboard-tour.spec.mjs` |
| 2 | persist değişmez (v39) | `s128_chrome_p24_inert_find_bar_tour` |
| 3 | `inert_find_bar_tour_stub` yasak | `verify-shell-chrome-p24-s128.mjs` |

```bash
cargo test -p lertiva-shell s128_
node scripts/verify-shell-chrome-p24-s128.mjs
```

## S129 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi | `SHELL_CHROME_P24_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p24-merge.mjs` |
| 3 | Rust kapı | `s129_chrome_p24_merge_docs_and_gate` |
| 4 | Deploy gate | `MERGE_DEPLOY_GATE.md` |
| 5 | `p24_merge_stub` yasak | `verify-shell-chrome-p24-s129.mjs` |

```bash
cargo test -p lertiva-shell s129_
node scripts/verify-shell-chrome-p24-s129.mjs
```
