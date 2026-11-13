# Kabuk Chrome P7 (P6 merge sonrası)

**Öncelik:** klavye turu ile kalan P3 kısayol paritesi.

| Faz | Konu | Durum |
|-----|------|--------|
| **S56** | Tur: Ctrl+Shift+E site izinleri + kapı (persist v39) | ✓ |
| **S57** | Tur: Ctrl++/−/0 yakınlaştırma + kapı (persist v39) | ✓ |
| **S58** | Tur: Ctrl+→ ileri + kapı (persist v39) | ✓ |
| **S59** | Tur: Alt+Home ana sayfa + kapı (persist v39) | ✓ |
| **S60** | Tur: Ctrl+H geçmiş + kapı (persist v39) | ✓ |
| **S61** | Tur: Ctrl+J indirme rafı + kapı (persist v39) | ✓ |
| **S62** | Tur: Ctrl+Shift+J sayfa indir + kapı (persist v39) | ✓ |
| **S63** | Tur: Ctrl+, ayarlar + kapı (persist v39) | ✓ |
| **S64** | Tur: Ctrl+L omnibox + kapı (persist v39) | ✓ |
| **S65** | Tur: Ctrl+F sayfada bul + kapı (persist v39) | ✓ |
| **S66** | Tur: Ctrl+R yenile + kapı (persist v39) | ✓ |
| **S67** | Tur: Ctrl+← geri + kapı (persist v39) | ✓ |
| **S68** | Tur: Ctrl+Shift+T/P/G + kapı (persist v39) | ✓ |
| **S69** | P7 merge kapısı (persist v39) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P6_MERGE.md](SHELL_CHROME_P6_MERGE.md).

## S56 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tur P7 işaretçisi | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | Ctrl+Shift+E panel + IPC | aynı spec |
| 3 | Kapalı ayar → panel açılmaz | `P7 S56 shortcut setting gates` |
| 4 | persist değişmez (v39) | `s56_chrome_p7_keyboard_tour_site_permissions` |
| 5 | `keyboard_tour_p7_stub` yasak | `verify-shell-chrome-p7-s56.mjs` |

```bash
cargo test -p lertiva-shell s56_
node scripts/verify-shell-chrome-p7-s56.mjs
```

## S57 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tur P7 yakınlaştırma | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | Ctrl++/−/0 → zoom IPC | `shell_zoom_adjust` / `shell_zoom_reset` |
| 3 | Kapalı ayar → zoom yok | `P7 S57 shortcut setting gates` |
| 4 | persist değişmez (v39) | `s57_chrome_p7_keyboard_tour_zoom` |
| 5 | `keyboard_tour_p7_s57_stub` yasak | `verify-shell-chrome-p7-s57.mjs` |

```bash
cargo test -p lertiva-shell s57_
node scripts/verify-shell-chrome-p7-s57.mjs
```

## S58 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tur Ctrl+→ | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | `shell_go_forward` IPC | aynı spec |
| 3 | Kapalı ayar → ileri yok | `P7 S58 shortcut setting gates` |
| 4 | persist değişmez (v39) | `s58_chrome_p7_keyboard_tour_history_forward` |
| 5 | `keyboard_tour_p7_s58_stub` yasak | `verify-shell-chrome-p7-s58.mjs` |

```bash
cargo test -p lertiva-shell s58_
node scripts/verify-shell-chrome-p7-s58.mjs
```

## S59 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tur Alt+Home | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | `shell_navigate_home` IPC | aynı spec |
| 3 | Kapalı ayar → ana sayfa yok | `P7 S59 shortcut setting gates` |
| 4 | persist değişmez (v39) | `s59_chrome_p7_keyboard_tour_home` |
| 5 | `keyboard_tour_p7_s59_stub` yasak | `verify-shell-chrome-p7-s59.mjs` |

```bash
cargo test -p lertiva-shell s59_
node scripts/verify-shell-chrome-p7-s59.mjs
```

## S60 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tur Ctrl+H panel | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | Kapalı ayar → panel + IPC yok | `P7 S60 shortcut setting gates` |
| 3 | persist değişmez (v39) | `s60_chrome_p7_keyboard_tour_history` |
| 4 | `keyboard_tour_p7_s60_stub` yasak | `verify-shell-chrome-p7-s60.mjs` |

```bash
cargo test -p lertiva-shell s60_
node scripts/verify-shell-chrome-p7-s60.mjs
```

## S61 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tur Ctrl+J raf | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | `focus_download_shelf` invoke log | aynı spec |
| 3 | Kapalı ayar → raf odak yok | `P7 S61 shortcut setting gates` |
| 4 | persist değişmez (v39) | `s61_chrome_p7_keyboard_tour_downloads_shelf` |
| 5 | `keyboard_tour_p7_s61_stub` yasak | `verify-shell-chrome-p7-s61.mjs` |

```bash
cargo test -p lertiva-shell s61_
node scripts/verify-shell-chrome-p7-s61.mjs
```

## S62 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tur Ctrl+Shift+J | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | `shell_download_active_tab` | aynı spec |
| 3 | Kapalı ayar → indirme yok | `P7 S62 shortcut setting gates` |
| 4 | persist değişmez (v39) | `s62_chrome_p7_keyboard_tour_active_download` |
| 5 | `keyboard_tour_p7_s62_stub` yasak | `verify-shell-chrome-p7-s62.mjs` |

```bash
cargo test -p lertiva-shell s62_
node scripts/verify-shell-chrome-p7-s62.mjs
```

## S63 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tur Ctrl+, panel | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | Kapalı ayar → panel açılmaz | `P7 S63 shortcut setting gates` |
| 3 | persist değişmez (v39) | `s63_chrome_p7_keyboard_tour_shell_settings` |
| 4 | `keyboard_tour_p7_s63_stub` yasak | `verify-shell-chrome-p7-s63.mjs` |

```bash
cargo test -p lertiva-shell s63_
node scripts/verify-shell-chrome-p7-s63.mjs
```

## S64 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tur Ctrl+L odak | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | Kapalı ayar → omnibox odaklanmaz | `P7 S64 shortcut setting gates` |
| 3 | persist değişmez (v39) | `s64_chrome_p7_keyboard_tour_omnibox` |
| 4 | `keyboard_tour_p7_s64_stub` yasak | `verify-shell-chrome-p7-s64.mjs` |

```bash
cargo test -p lertiva-shell s64_
node scripts/verify-shell-chrome-p7-s64.mjs
```

## S65 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tur Ctrl+F çubuğu | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | Kapalı ayar → çubuk + IPC yok | `P7 S65 shortcut setting gates` |
| 3 | persist değişmez (v39) | `s65_chrome_p7_keyboard_tour_find_in_page` |
| 4 | `keyboard_tour_p7_s65_stub` yasak | `verify-shell-chrome-p7-s65.mjs` |

```bash
cargo test -p lertiva-shell s65_
node scripts/verify-shell-chrome-p7-s65.mjs
```

## S66 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tur Ctrl+R → `refresh_tab` | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | Kapalı ayar → yenileme yok | `P7 S66 shortcut setting gates` |
| 3 | persist değişmez (v39) | `s66_chrome_p7_keyboard_tour_refresh` |
| 4 | `keyboard_tour_p7_s66_stub` yasak | `verify-shell-chrome-p7-s66.mjs` |

```bash
cargo test -p lertiva-shell s66_
node scripts/verify-shell-chrome-p7-s66.mjs
```

## S67 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tur Ctrl+← → `shell_go_back` | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | Kapalı ayar → geri yok (S58 ileri ile çift) | `P7 S67 shortcut setting gates` |
| 3 | persist değişmez (v39) | `s67_chrome_p7_keyboard_tour_history_back` |
| 4 | `keyboard_tour_p7_s67_stub` yasak | `verify-shell-chrome-p7-s67.mjs` |

```bash
cargo test -p lertiva-shell s67_
node scripts/verify-shell-chrome-p7-s67.mjs
```

## S68 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tur sekme akorları | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | Kapalı ayar → T/P/G IPC yok | `P7 S68 shortcut setting gates` |
| 3 | persist değişmez (v39) | `s68_chrome_p7_keyboard_tour_tab_chords` |
| 4 | `keyboard_tour_p7_s68_stub` yasak | `verify-shell-chrome-p7-s68.mjs` |

```bash
cargo test -p lertiva-shell s68_
node scripts/verify-shell-chrome-p7-s68.mjs
```

**Merge:** [SHELL_CHROME_P7_MERGE.md](SHELL_CHROME_P7_MERGE.md) · `node scripts/verify-shell-chrome-p7-merge.mjs`

## S69 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi + yığın | `SHELL_CHROME_P7_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p7-merge.mjs` |
| 3 | Rust kapı testi | `s69_chrome_p7_merge_docs_and_gate` |
| 4 | Deploy gate atıfı | `MERGE_DEPLOY_GATE.md` |
| 5 | `p7_merge_stub` yasak | `verify-shell-chrome-p7-s69.mjs` |

```bash
cargo test -p lertiva-shell s69_
node scripts/verify-shell-chrome-p7-s69.mjs
```
