# Kabuk Chrome P6 (P5 merge sonrası)

**Öncelik:** klavye turu ve P5 kısayol paritesi doğrulaması.

| Faz | Konu | Durum |
|-----|------|--------|
| **S52** | Playwright turu: Ctrl+J / Ctrl+H / Ctrl+Shift+J (persist v39) | ✓ |
| **S53** | Tur: Ctrl+W / Ctrl+, (persist v39) | ✓ |
| **S54** | Tur: Ctrl+Shift+T/P/G + kapalı Ctrl+W (persist v39) | ✓ |
| **S55** | P6 merge kapısı (persist v39) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P5_MERGE.md](SHELL_CHROME_P5_MERGE.md).

## S52 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tur P6 işaretçisi | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | Ctrl+J / Ctrl+H / Ctrl+Shift+J adımları | aynı spec |
| 3 | persist değişmez (v39) | `s52_chrome_p6_keyboard_tour_extend` |
| 4 | Yerel tur | `node scripts/run-shell-keyboard-tour.mjs` |
| 5 | `keyboard_tour_p6_stub` yasak | `verify-shell-chrome-p6-s52.mjs` |

```bash
cargo test -p lertiva-shell s52_
node scripts/verify-shell-chrome-p6-s52.mjs
```

## S53 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tur S53 işaretçisi | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | Ctrl+W / Ctrl+, adımları | aynı spec |
| 3 | persist değişmez (v39) | `s53_chrome_p6_keyboard_tour_close_settings` |
| 4 | Yerel tur | `node scripts/run-shell-keyboard-tour.mjs` |
| 5 | `keyboard_tour_s53_stub` yasak | `verify-shell-chrome-p6-s53.mjs` |

```bash
cargo test -p lertiva-shell s53_
node scripts/verify-shell-chrome-p6-s53.mjs
```

## S54 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tur chord + gate testleri | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | Ctrl+Shift+T/P/G invoke log | aynı spec |
| 3 | Kapalı `close_tab` → Ctrl+W yok | aynı spec (`P6 S54 shortcut setting gates`) |
| 4 | persist değişmez (v39) | `s54_chrome_p6_keyboard_tour_gates` |
| 5 | `keyboard_tour_s54_stub` yasak | `verify-shell-chrome-p6-s54.mjs` |

```bash
cargo test -p lertiva-shell s54_
node scripts/verify-shell-chrome-p6-s54.mjs
```

**Merge:** [SHELL_CHROME_P6_MERGE.md](SHELL_CHROME_P6_MERGE.md) · `node scripts/verify-shell-chrome-p6-merge.mjs`

## S55 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi + yığın | `SHELL_CHROME_P6_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p6-merge.mjs` |
| 3 | Rust kapı testi | `s55_chrome_p6_merge_docs_and_gate` |
| 4 | Deploy gate atıfı | `MERGE_DEPLOY_GATE.md` |
| 5 | `p6_merge_stub` yasak | `verify-shell-chrome-p6-s55.mjs` |

```bash
cargo test -p lertiva-shell s55_
node scripts/verify-shell-chrome-p6-s55.mjs
```
