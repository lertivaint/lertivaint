# Kabuk Chrome P11 (P10 merge sonrası)

**Öncelik:** yan panel klavye / odak UX.

| Faz | Konu | Durum |
|-----|------|--------|
| **S87** | Panel açılınca Kapat düğmesine odak (persist v39) | ✓ |
| **S88** | Panel kapanınca toolbar düğmesine odak (persist v39) | ✓ |
| **S89** | Tur: site izinleri + ayarlar odak döngüsü (persist v39) | ✓ |
| **S90** | P11 merge kapısı | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P10_MERGE.md](SHELL_CHROME_P10_MERGE.md).

## S87 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `focusChromeSidePanelClose` | `shell-chrome.js` |
| 2 | Açılışta `.chrome-side-panel-close` odaklanır | `toggleSidePanel` |
| 3 | Klavye turu (geçmiş paneli) | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s87_chrome_p11_side_panel_open_focus_close` |
| 5 | `side_panel_open_focus_close_stub` yasak | `verify-shell-chrome-p11-s87.mjs` |

```bash
cargo test -p lertiva-shell s87_
node scripts/verify-shell-chrome-p11-s87.mjs
```

## S88 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `focusChromeSidePanelToggle` + eşleme | `shell-chrome.js` |
| 2 | Kapanışta ilgili `#*-toggle` odaklanır | `toggleSidePanel` |
| 3 | Klavye turu (geçmiş + Escape) | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s88_chrome_p11_side_panel_close_focus_toggle` |
| 5 | `side_panel_close_focus_toggle_stub` yasak | `verify-shell-chrome-p11-s88.mjs` |

```bash
cargo test -p lertiva-shell s88_
node scripts/verify-shell-chrome-p11-s88.mjs
```

## S89 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Üç panel toggle eşlemesi | `CHROME_SIDE_PANEL_TOGGLE` |
| 2 | Site izinleri Kapat + toggle turu | `e2e/shell-keyboard-tour.spec.mjs` |
| 3 | Ayarlar Kapat + toggle turu | aynı spec |
| 4 | persist değişmez (v39) | `s89_chrome_p11_side_panel_focus_tour_extend` |
| 5 | `side_panel_focus_tour_extend_stub` yasak | `verify-shell-chrome-p11-s89.mjs` |

```bash
cargo test -p lertiva-shell s89_
node scripts/verify-shell-chrome-p11-s89.mjs
```

**Merge:** [SHELL_CHROME_P11_MERGE.md](SHELL_CHROME_P11_MERGE.md) · `node scripts/verify-shell-chrome-p11-merge.mjs`

## S90 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi + yığın | `SHELL_CHROME_P11_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p11-merge.mjs` |
| 3 | Rust kapı testi | `s90_chrome_p11_merge_docs_and_gate` |
| 4 | Deploy gate atıfı | `MERGE_DEPLOY_GATE.md` |
| 5 | `p11_merge_stub` yasak | `verify-shell-chrome-p11-s90.mjs` |

```bash
cargo test -p lertiva-shell s90_
node scripts/verify-shell-chrome-p11-s90.mjs
```
