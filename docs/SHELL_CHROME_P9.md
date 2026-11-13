# Kabuk Chrome P9 (P8 merge sonrası)

**Öncelik:** ayarlar paneli kaydet / düzen UX.

| Faz | Konu | Durum |
|-----|------|--------|
| **S76** | Kaydet eylemleri fieldset (persist v39) | ✓ |
| **S77** | Kaydırılabilir ayarlar gövdesi (persist v39) | ✓ |
| **S78** | Fieldset sırası (Görünüm→…→Profil) (persist v39) | ✓ |
| **S79** | Sabit Kaydet çubuğu (gövde dışı) (persist v39) | ✓ |
| **S80** | Kaydet sonrası durum metni (persist v39) | ✓ |
| **S81** | P9 merge kapısı | ✓ (bu dal) |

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
| 2 | Kaydırılan fieldset'ler gövdede | S79+ ile kaydet dışarıda |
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
| 1 | DOM sırası (gövde) | görünüm → kısayollar → indirme → profil |
| 2 | Klavye turu | `e2e/shell-keyboard-tour.spec.mjs` (kardeş `~` seçicileri) |
| 3 | persist değişmez (v39) | `s78_chrome_p9_settings_section_order` |
| 4 | `settings_section_order_stub` yasak | `verify-shell-chrome-p9-s78.mjs` |

```bash
cargo test -p lertiva-shell s78_
node scripts/verify-shell-chrome-p9-s78.mjs
```

## S79 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `#shell-settings-actions-group` panelin doğrudan çocuğu | `index.html` |
| 2 | Kaydet gövde dışında | `#shell-settings-body` içinde yok |
| 3 | Klavye turu | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | Sabit alt çubuk CSS | `styles.css` |
| 5 | persist değişmez (v39) | `s79_chrome_p9_settings_sticky_save` |
| 6 | `settings_sticky_save_stub` yasak | `verify-shell-chrome-p9-s79.mjs` |

```bash
cargo test -p lertiva-shell s79_
node scripts/verify-shell-chrome-p9-s79.mjs
```

## S80 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `#shell-settings-save-status` + `role="status"` | `index.html` |
| 2 | Başarılı kayıtta metin | `main.js` + `shell-settings-saved-status` |
| 3 | Panel yenilenince temizlenir | `refreshSettingsPanel` |
| 4 | Klavye turu | `e2e/shell-keyboard-tour.spec.mjs` |
| 5 | persist değişmez (v39) | `s80_chrome_p9_settings_save_status` |
| 6 | `settings_save_status_stub` yasak | `verify-shell-chrome-p9-s80.mjs` |

```bash
cargo test -p lertiva-shell s80_
node scripts/verify-shell-chrome-p9-s80.mjs
```

**Merge:** [SHELL_CHROME_P9_MERGE.md](SHELL_CHROME_P9_MERGE.md) · `node scripts/verify-shell-chrome-p9-merge.mjs`

## S81 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi + yığın | `SHELL_CHROME_P9_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p9-merge.mjs` |
| 3 | Rust kapı testi | `s81_chrome_p9_merge_docs_and_gate` |
| 4 | Deploy gate atıfı | `MERGE_DEPLOY_GATE.md` |
| 5 | `p9_merge_stub` yasak | `verify-shell-chrome-p9-s81.mjs` |

```bash
cargo test -p lertiva-shell s81_
node scripts/verify-shell-chrome-p9-s81.mjs
```
