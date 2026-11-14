# Kabuk Chrome P27 (P26 merge sonrası)

**Öncelik:** inert kapsamı — sekme şeridi ve omnibox (`#tabs` şeridi, adres çubuğu).

| Faz | Konu | Durum |
|-----|------|--------|
| **S136** | tab-strip + omnibox inert (persist v39) | ✓ (bu dal) |
| **S137** | Tur: üç panelde | ✓ (bu dal) |
| **S138** | P27 merge kapısı | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P26.md](SHELL_CHROME_P26.md) · main merge **#735**.

## S136 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `CHROME_SIDE_PANEL_INERT_TARGETS` | `shell-chrome.js` |
| 2 | Klavye turu (geçmiş aç/kapa) | `e2e/shell-keyboard-tour.spec.mjs` |
| 3 | persist v39 | `s136_chrome_p27_inert_omnibox_tab_strip` |
| 4 | `inert_omnibox_stub` yasak | `verify-shell-chrome-p27-s136.mjs` |

```bash
cargo test -p lertiva-shell s136_
node scripts/verify-shell-chrome-p27-s136.mjs
```

## S137 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Başlangıç + site/ayarlar omnibox inert | `shell-keyboard-tour.spec.mjs` |
| 2 | persist değişmez (v39) | `s137_chrome_p27_inert_omnibox_tab_strip_tour` |
| 3 | `inert_omnibox_tour_stub` yasak | `verify-shell-chrome-p27-s137.mjs` |

```bash
cargo test -p lertiva-shell s137_
node scripts/verify-shell-chrome-p27-s137.mjs
```

## S138 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi | `SHELL_CHROME_P27_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p27-merge.mjs` |
| 3 | Rust kapı | `s138_chrome_p27_merge_docs_and_gate` |

```bash
cargo test -p lertiva-shell s138_
node scripts/verify-shell-chrome-p27-s138.mjs
node scripts/verify-shell-chrome-p27-merge.mjs
```