# Kabuk Chrome P20 (P19 merge sonrası)

**Öncelik:** yan panel Tab odak tuzağı.

| Faz | Konu | Durum |
|-----|------|--------|
| **S115** | `handleChromeSidePanelTabTrap` (persist v39) | ✓ |
| **S116** | Tur: ayarlar Shift+Tab tuzağı | ✓ |
| **S117** | P20 merge kapısı | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P19_MERGE.md](SHELL_CHROME_P19_MERGE.md).

## S115 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tab tuzağı son / ilk odak | `shell-chrome.js` |
| 2 | `initChromeSidePanels` kaydı | aynı dosya |
| 3 | Klavye turu (geçmiş) | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s115_chrome_p20_side_panel_tab_trap` |
| 5 | `side_panel_tab_trap_stub` yasak | `verify-shell-chrome-p20-s115.mjs` |

```bash
cargo test -p lertiva-shell s115_
node scripts/verify-shell-chrome-p20-s115.mjs
```

## S116 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Ayarlar paneli Shift+Tab tuzağı | `shell-keyboard-tour.spec.mjs` |
| 2 | persist değişmez (v39) | `s116_chrome_p20_tab_trap_tour` |
| 3 | `tab_trap_tour_stub` yasak | `verify-shell-chrome-p20-s116.mjs` |

```bash
cargo test -p lertiva-shell s116_
node scripts/verify-shell-chrome-p20-s116.mjs
```

## S117 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi + yığın | `SHELL_CHROME_P20_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p20-merge.mjs` |
| 3 | Rust kapı testi | `s117_chrome_p20_merge_docs_and_gate` |
| 4 | Deploy gate atıfı | `MERGE_DEPLOY_GATE.md` |
| 5 | `p20_merge_stub` yasak | `verify-shell-chrome-p20-s117.mjs` |

```bash
cargo test -p lertiva-shell s117_
node scripts/verify-shell-chrome-p20-s117.mjs
```
