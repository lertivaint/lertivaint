# Kabuk Chrome P25 (P24 merge sonrası)

**Öncelik:** inert kapsamı — yer imi çubuğu (`#bookmark-bar`).

| Faz | Konu | Durum |
|-----|------|--------|
| **S130** | `#bookmark-bar` inert (persist v39) | ✓ |
| **S131** | Tur: bookmark-bar inert üç panelde | ✓ (bu dal) |
| **S132** | P25 merge kapısı | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P24.md](SHELL_CHROME_P24.md) · main merge **#724**.

## S130 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Genişletilmiş `CHROME_SIDE_PANEL_INERT_TARGETS` | `shell-chrome.js` |
| 2 | Klavye turu (geçmiş panel aç/kapa) | `e2e/shell-keyboard-tour.spec.mjs` |
| 3 | persist değişmez (v39) | `s130_chrome_p25_inert_bookmark_bar` |
| 4 | `inert_bookmark_bar_stub` yasak | `verify-shell-chrome-p25-s130.mjs` |

```bash
cargo test -p lertiva-shell s130_
node scripts/verify-shell-chrome-p25-s130.mjs
```

## S131 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Başlangıç + site/ayarlar bookmark-bar inert | `shell-keyboard-tour.spec.mjs` |
| 2 | persist değişmez (v39) | `s131_chrome_p25_inert_bookmark_bar_tour` |
| 3 | `inert_bookmark_bar_tour_stub` yasak | `verify-shell-chrome-p25-s131.mjs` |

```bash
cargo test -p lertiva-shell s131_
node scripts/verify-shell-chrome-p25-s131.mjs
```

## S132 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi | `SHELL_CHROME_P25_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p25-merge.mjs` |
| 3 | Rust kapı | `s132_chrome_p25_merge_docs_and_gate` |
| 4 | Deploy gate | `MERGE_DEPLOY_GATE.md` |
| 5 | `p25_merge_stub` yasak | `verify-shell-chrome-p25-s132.mjs` |

```bash
cargo test -p lertiva-shell s132_
node scripts/verify-shell-chrome-p25-s132.mjs
```