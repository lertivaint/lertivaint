# Kabuk Chrome P29 (P28 merge sonrası)

**Öncelik:** header içi `#chrome-panels` (DevTools / uzantı / PWA şeridi) yan panel açıkken inert.

| Faz | Konu | Durum |
|-----|------|--------|
| **S142** | `#chrome-panels` inert (persist v39) | ✓ |
| **S143** | Tur: üç panelde | ✓ |
| **S144** | P29 merge kapısı | ✓ |

**Önkoşul:** [SHELL_CHROME_P28.md](SHELL_CHROME_P28.md) · main merge **#738**.

## S142 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `id="chrome-panels"` + inert hedefi | `index.html`, `shell-chrome.js` |
| 2 | Klavye turu (geçmiş) | `shell-keyboard-tour.spec.mjs` |
| 3 | persist v39 | `s142_chrome_p29_inert_chrome_panels` |
| 4 | `inert_chrome_panels_stub` yasak | `verify-shell-chrome-p29-s142.mjs` |

```bash
cargo test -p lertiva-shell s142_
node scripts/verify-shell-chrome-p29-s142.mjs
```

## S143 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Başlangıç + site/ayarlar `#chrome-panels` inert | `shell-keyboard-tour.spec.mjs` |
| 2 | persist v39 | `s143_chrome_p29_inert_chrome_panels_tour` |
| 3 | `inert_chrome_panels_tour_stub` yasak | `verify-shell-chrome-p29-s143.mjs` |

```bash
cargo test -p lertiva-shell s143_
node scripts/verify-shell-chrome-p29-s143.mjs
```

## S144 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi | `SHELL_CHROME_P29_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p29-merge.mjs` |
| 3 | Rust kapı | `s144_chrome_p29_merge_docs_and_gate` |

```bash
cargo test -p lertiva-shell s144_
node scripts/verify-shell-chrome-p29-s144.mjs
node scripts/verify-shell-chrome-p29-merge.mjs
```