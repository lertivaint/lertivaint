# Kabuk Chrome P8 (P7 merge sonrası)

**Öncelik:** ayarlar paneli kısayol UX.

| Faz | Konu | Durum |
|-----|------|--------|
| **S70** | Ayarlarda kısayol grubu (`fieldset`) (persist v39) | ✓ |
| **S71** | Alt+Home onay kutusu grupta (persist v39) | ✓ |
| **S72** | İndirme ayarları fieldset (persist v39) | ✓ |
| **S73** | Profil + başlangıç fieldset (persist v39) | ✓ |
| **S74** | Görünüm fieldset (persist v39) | ✓ |
| **S75** | P8 merge kapısı | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P7_MERGE.md](SHELL_CHROME_P7_MERGE.md).

## S70 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `#shell-settings-shortcuts-group` | `index.html` |
| 2 | EN/TR başlık | `shell-settings-shortcuts-heading` |
| 3 | Klavye turu | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s70_chrome_p8_settings_shortcuts_group` |
| 5 | `settings_shortcuts_group_stub` yasak | `verify-shell-chrome-p8-s70.mjs` |

```bash
cargo test -p lertiva-shell s70_
node scripts/verify-shell-chrome-p8-s70.mjs
```

## S71 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `settings-home-keyboard-shortcut` grupta | `index.html` |
| 2 | Klavye turu | `e2e/shell-keyboard-tour.spec.mjs` |
| 3 | persist değişmez (v39) | `s71_chrome_p8_home_shortcut_in_group` |
| 4 | `home_shortcut_in_group_stub` yasak | `verify-shell-chrome-p8-s71.mjs` |

```bash
cargo test -p lertiva-shell s71_
node scripts/verify-shell-chrome-p8-s71.mjs
```

## S72 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `#shell-settings-downloads-group` | `index.html` |
| 2 | Kayıt yeri + dizin + Enter yeniden dene | aynı fieldset |
| 3 | Klavye turu | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s72_chrome_p8_settings_downloads_group` |
| 5 | `settings_downloads_group_stub` yasak | `verify-shell-chrome-p8-s72.mjs` |

```bash
cargo test -p lertiva-shell s72_
node scripts/verify-shell-chrome-p8-s72.mjs
```

## S73 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `#shell-settings-profile-group` | `index.html` |
| 2 | Profil + başlangıç aynı grupta | aynı fieldset |
| 3 | Klavye turu | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s73_chrome_p8_settings_profile_group` |
| 5 | `settings_profile_group_stub` yasak | `verify-shell-chrome-p8-s73.mjs` |

```bash
cargo test -p lertiva-shell s73_
node scripts/verify-shell-chrome-p8-s73.mjs
```

## S74 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `#shell-settings-appearance-group` | `index.html` |
| 2 | Zoom / ana sayfa / arama / çubuklar grupta | aynı fieldset |
| 3 | Klavye turu | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s74_chrome_p8_settings_appearance_group` |
| 5 | `settings_appearance_group_stub` yasak | `verify-shell-chrome-p8-s74.mjs` |

```bash
cargo test -p lertiva-shell s74_
node scripts/verify-shell-chrome-p8-s74.mjs
```

**Merge:** [SHELL_CHROME_P8_MERGE.md](SHELL_CHROME_P8_MERGE.md) · `node scripts/verify-shell-chrome-p8-merge.mjs`

## S75 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi + yığın | `SHELL_CHROME_P8_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p8-merge.mjs` |
| 3 | Rust kapı testi | `s75_chrome_p8_merge_docs_and_gate` |
| 4 | Deploy gate atıfı | `MERGE_DEPLOY_GATE.md` |
| 5 | `p8_merge_stub` yasak | `verify-shell-chrome-p8-s75.mjs` |

```bash
cargo test -p lertiva-shell s75_
node scripts/verify-shell-chrome-p8-s75.mjs
```
