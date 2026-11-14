# Kabuk Chrome P28 (P27 merge sonrası)

**Öncelik:** `#nav-form` nav chrome inert — yan panel toggle düğmeleri **inert dışında** kalır.

| Faz | Konu | Durum |
|-----|------|--------|
| **S139** | `#nav-form-chrome` + `#nav-form-actions` (persist v39) | ✓ |
| **S140** | Tur: üç panelde | ✓ |
| **S141** | P28 merge kapısı | ✓ |

**Önkoşul:** [SHELL_CHROME_P27.md](SHELL_CHROME_P27.md) · main merge **#737**.

## S139 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | HTML sarmalayıcılar + inert hedefleri | `index.html`, `shell-chrome.js` |
| 2 | Panel toggle inert değil (geçmiş açık) | `shell-keyboard-tour.spec.mjs` |
| 3 | persist v39 | `s139_chrome_p28_inert_nav_form` |
| 4 | `inert_nav_form_stub` yasak | `verify-shell-chrome-p28-s139.mjs` |

```bash
cargo test -p lertiva-shell s139_
node scripts/verify-shell-chrome-p28-s139.mjs
```

## S140 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Başlangıç + site/ayarlar nav-form inert | `shell-keyboard-tour.spec.mjs` |
| 2 | Açık panelde ilgili toggle inert değil | tur |
| 3 | persist v39 | `s140_chrome_p28_inert_nav_form_tour` |
| 4 | `inert_nav_form_tour_stub` yasak | `verify-shell-chrome-p28-s140.mjs` |

```bash
cargo test -p lertiva-shell s140_
node scripts/verify-shell-chrome-p28-s140.mjs
```

## S141 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi | `SHELL_CHROME_P28_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p28-merge.mjs` |
| 3 | Rust kapı | `s141_chrome_p28_merge_docs_and_gate` |

```bash
cargo test -p lertiva-shell s141_
node scripts/verify-shell-chrome-p28-s141.mjs
node scripts/verify-shell-chrome-p28-merge.mjs
```