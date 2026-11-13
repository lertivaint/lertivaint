# Kabuk Chrome P9 (P8 merge sonrası)

**Öncelik:** ayarlar paneli kaydet / düzen UX.

| Faz | Konu | Durum |
|-----|------|--------|
| **S76** | Kaydet eylemleri fieldset (persist v39) | ✓ |
| **S77** | Kaydırılabilir ayarlar gövdesi (persist v39) | ✓ |
| **S78** | Fieldset sırası (Görünüm→…→Profil→Kaydet) (persist v39) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P8_MERGE.md](SHELL_CHROME_P8_MERGE.md).

## S76 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `#shell-settings-actions-group` | `index.html` |
| 2 | `#shell-settings-save` grupta | aynı fieldset |
| 3 | Klavye turu | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s76_chrome_p9_settings_actions_group` |
| 5 | `settings_actions_group_stub` yasak | `verify-shell-chrome-p9-s76.mjs` |

```bash
cargo test -p lertiva-shell s76_
node scripts/verify-shell-chrome-p9-s76.mjs
```

## S77 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `#shell-settings-body` | `index.html` |
| 2 | Tüm fieldset'ler gövdede | `shell-settings-actions-group` dahil |
| 3 | Klavye turu | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | Kaydırma CSS | `styles.css` (`overflow-y: auto`) |
| 5 | persist değişmez (v39) | `s77_chrome_p9_settings_scroll_body` |
| 6 | `settings_scroll_body_stub` yasak | `verify-shell-chrome-p9-s77.mjs` |

```bash
cargo test -p lertiva-shell s77_
node scripts/verify-shell-chrome-p9-s77.mjs
```

## S78 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | DOM sırası | görünüm → kısayollar → indirme → profil → kaydet |
| 2 | Klavye turu | `e2e/shell-keyboard-tour.spec.mjs` (kardeş `~` seçicileri) |
| 3 | persist değişmez (v39) | `s78_chrome_p9_settings_section_order` |
| 4 | `settings_section_order_stub` yasak | `verify-shell-chrome-p9-s78.mjs` |

```bash
cargo test -p lertiva-shell s78_
node scripts/verify-shell-chrome-p9-s78.mjs
```
