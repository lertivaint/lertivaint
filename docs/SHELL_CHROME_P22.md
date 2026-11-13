# Kabuk Chrome P22 (P21 merge sonrası)

**Öncelik:** inert kapsamı — durum / hata bölgeleri.

| Faz | Konu | Durum |
|-----|------|--------|
| **S121** | `#nav-error` + `#render-status` inert (persist v39) | ✓ |
| **S122** | Tur: inert durum bölgeleri üç panelde | ✓ |
| **S123** | P22 merge kapısı | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P21_MERGE.md](SHELL_CHROME_P21_MERGE.md).

## S121 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Genişletilmiş `CHROME_SIDE_PANEL_INERT_TARGETS` | `shell-chrome.js` |
| 2 | Klavye turu (geçmiş) | `e2e/shell-keyboard-tour.spec.mjs` |
| 3 | persist değişmez (v39) | `s121_chrome_p22_inert_status_regions` |
| 4 | `inert_status_stub` yasak | `verify-shell-chrome-p22-s121.mjs` |

```bash
cargo test -p lertiva-shell s121_
node scripts/verify-shell-chrome-p22-s121.mjs
```

## S122 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Başlangıç + site/ayarlar inert | `shell-keyboard-tour.spec.mjs` |
| 2 | persist değişmez (v39) | `s122_chrome_p22_inert_status_tour` |
| 3 | `inert_status_tour_stub` yasak | `verify-shell-chrome-p22-s122.mjs` |

```bash
cargo test -p lertiva-shell s122_
node scripts/verify-shell-chrome-p22-s122.mjs
```

## S123 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi | `SHELL_CHROME_P22_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p22-merge.mjs` |
| 3 | Rust kapı | `s123_chrome_p22_merge_docs_and_gate` |
| 4 | Deploy gate | `MERGE_DEPLOY_GATE.md` |
| 5 | `p22_merge_stub` yasak | `verify-shell-chrome-p22-s123.mjs` |

```bash
cargo test -p lertiva-shell s123_
node scripts/verify-shell-chrome-p22-s123.mjs
```
