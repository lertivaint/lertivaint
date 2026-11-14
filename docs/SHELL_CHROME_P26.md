# Kabuk Chrome P26 (P25 merge sonrası)

**Öncelik:** inert kapsamı — indirme çubuğu ve raf (`#download-shelf-toolbar`, `#download-shelf`).

| Faz | Konu | Durum |
|-----|------|--------|
| **S133** | download shelf inert (persist v39) | ✓ |
| **S134** | Tur: üç panelde | ✓ (bu dal) |
| **S135** | P26 merge kapısı | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P25.md](SHELL_CHROME_P25.md) · main merge **#728**.

## S133 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Genişletilmiş `CHROME_SIDE_PANEL_INERT_TARGETS` | `shell-chrome.js` |
| 2 | Klavye turu (geçmiş panel aç/kapa) | `e2e/shell-keyboard-tour.spec.mjs` |
| 3 | persist değişmez (v39) | `s133_chrome_p26_inert_download_shelf` |
| 4 | `inert_download_shelf_stub` yasak | `verify-shell-chrome-p26-s133.mjs` |

```bash
cargo test -p lertiva-shell s133_
node scripts/verify-shell-chrome-p26-s133.mjs
```

## S134 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Başlangıç + site/ayarlar download inert | `shell-keyboard-tour.spec.mjs` |
| 2 | persist değişmez (v39) | `s134_chrome_p26_inert_download_shelf_tour` |
| 3 | `inert_download_shelf_tour_stub` yasak | `verify-shell-chrome-p26-s134.mjs` |

```bash
cargo test -p lertiva-shell s134_
node scripts/verify-shell-chrome-p26-s134.mjs
```

## S135 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi | `SHELL_CHROME_P26_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p26-merge.mjs` |
| 3 | Rust kapı | `s135_chrome_p26_merge_docs_and_gate` |

```bash
cargo test -p lertiva-shell s135_
node scripts/verify-shell-chrome-p26-s135.mjs
```