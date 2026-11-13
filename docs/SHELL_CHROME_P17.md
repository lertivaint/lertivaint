# Kabuk Chrome P17 (P16 merge sonrası)

**Öncelik:** yan panel erişilebilir adlandırma (`aria-labelledby`).

| Faz | Konu | Durum |
|-----|------|--------|
| **S106** | Açık panel `aria-labelledby` → başlık id (persist v39) | ✓ |
| **S107** | Tur: üç panel labelledby geçişleri | ✓ |
| **S108** | P17 merge kapısı | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P16_MERGE.md](SHELL_CHROME_P16_MERGE.md).

## S106 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `syncChromeSidePanelLabelledBy` + `CHROME_SIDE_PANEL_TITLE` | `shell-chrome.js` |
| 2 | Başlık span id’leri | `index.html` |
| 3 | Klavye turu (geçmiş) | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s106_chrome_p17_side_panel_labelledby` |
| 5 | `side_panel_labelledby_stub` yasak | `verify-shell-chrome-p17-s106.mjs` |

```bash
cargo test -p lertiva-shell s106_
node scripts/verify-shell-chrome-p17-s106.mjs
```

## S107 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Başlangıç üç panel `aria-labelledby` yok | `shell-keyboard-tour.spec.mjs` |
| 2 | Site izinleri + ayarlar açık labelledby | aynı dosya |
| 3 | persist değişmez (v39) | `s107_chrome_p17_labelledby_tour` |
| 4 | `labelledby_tour_stub` yasak | `verify-shell-chrome-p17-s107.mjs` |

```bash
cargo test -p lertiva-shell s107_
node scripts/verify-shell-chrome-p17-s107.mjs
```

## S108 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi + yığın | `SHELL_CHROME_P17_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p17-merge.mjs` |
| 3 | Rust kapı testi | `s108_chrome_p17_merge_docs_and_gate` |
| 4 | Deploy gate atıfı | `MERGE_DEPLOY_GATE.md` |
| 5 | `p17_merge_stub` yasak | `verify-shell-chrome-p17-s108.mjs` |

```bash
cargo test -p lertiva-shell s108_
node scripts/verify-shell-chrome-p17-s108.mjs
```
