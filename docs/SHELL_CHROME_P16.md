# Kabuk Chrome P16 (P15 merge sonrası)

**Öncelik:** yan panel diyalog rolü.

| Faz | Konu | Durum |
|-----|------|--------|
| **S103** | Açık panel `role=dialog` + `aria-modal` (persist v39) | ✓ |
| **S104** | Tur: üç panel dialog/region geçişleri | ✓ |
| **S105** | P16 merge kapısı | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P15_MERGE.md](SHELL_CHROME_P15_MERGE.md).

## S103 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `syncChromeSidePanelDialogRole` | `shell-chrome.js` |
| 2 | `syncChromeSidePanelA11y` zinciri | aynı dosya |
| 3 | Klavye turu (geçmiş) | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s103_chrome_p16_side_panel_dialog_role` |
| 5 | `side_panel_dialog_role_stub` yasak | `verify-shell-chrome-p16-s103.mjs` |

```bash
cargo test -p lertiva-shell s103_
node scripts/verify-shell-chrome-p16-s103.mjs
```

## S104 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Başlangıç üç panel `role=region` | `shell-keyboard-tour.spec.mjs` |
| 2 | Site izinleri + ayarlar açık `dialog` | aynı dosya |
| 3 | persist değişmez (v39) | `s104_chrome_p16_dialog_role_tour` |
| 4 | `dialog_role_tour_stub` yasak | `verify-shell-chrome-p16-s104.mjs` |

```bash
cargo test -p lertiva-shell s104_
node scripts/verify-shell-chrome-p16-s104.mjs
```

## S105 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi + yığın | `SHELL_CHROME_P16_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p16-merge.mjs` |
| 3 | Rust kapı testi | `s105_chrome_p16_merge_docs_and_gate` |
| 4 | Deploy gate atıfı | `MERGE_DEPLOY_GATE.md` |
| 5 | `p16_merge_stub` yasak | `verify-shell-chrome-p16-s105.mjs` |

```bash
cargo test -p lertiva-shell s105_
node scripts/verify-shell-chrome-p16-s105.mjs
```
