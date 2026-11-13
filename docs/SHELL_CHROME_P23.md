# Kabuk Chrome P23 (P22 merge sonrası)

**Öncelik:** açık yan panel kök bayrağı (`data-chrome-side-panel-open`).

| Faz | Konu | Durum |
|-----|------|--------|
| **S124** | `syncChromeSidePanelOpenFlag` (persist v39) | ✓ |
| **S125** | Tur: open flag üç panelde | ✓ |
| **S126** | P23 merge kapısı | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P22_MERGE.md](SHELL_CHROME_P22_MERGE.md).

## S124 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `syncChromeSidePanelOpenFlag` | `shell-chrome.js` |
| 2 | Klavye turu (geçmiş) | `e2e/shell-keyboard-tour.spec.mjs` |
| 3 | persist değişmez (v39) | `s124_chrome_p23_side_panel_open_flag` |
| 4 | `side_panel_open_flag_stub` yasak | `verify-shell-chrome-p23-s124.mjs` |

```bash
cargo test -p lertiva-shell s124_
node scripts/verify-shell-chrome-p23-s124.mjs
```

## S125 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Başlangıç + site/ayarlar open flag | `shell-keyboard-tour.spec.mjs` |
| 2 | persist değişmez (v39) | `s125_chrome_p23_side_panel_open_tour` |
| 3 | `side_panel_open_tour_stub` yasak | `verify-shell-chrome-p23-s125.mjs` |

```bash
cargo test -p lertiva-shell s125_
node scripts/verify-shell-chrome-p23-s125.mjs
```

## S126 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi | `SHELL_CHROME_P23_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p23-merge.mjs` |
| 3 | Rust kapı | `s126_chrome_p23_merge_docs_and_gate` |
| 4 | Deploy gate | `MERGE_DEPLOY_GATE.md` |
| 5 | `p23_merge_stub` yasak | `verify-shell-chrome-p23-s126.mjs` |

```bash
cargo test -p lertiva-shell s126_
node scripts/verify-shell-chrome-p23-s126.mjs
```
