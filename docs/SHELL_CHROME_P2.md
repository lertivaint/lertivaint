# Kabuk Chrome P2 (P1 merge sonrası)

**Öncelik:** ayarların davranışa bağlanması ve günlük Chrome paritesi.

| Faz | Konu | Durum |
|-----|------|--------|
| **S21** | Varsayılan zoom (yeni sekmeler + sıfırla, persist v13) | ✓ |
| **S22** | Site başına zoom hafızası (persist v14) | ✓ |
| **S23** | Ana sayfa düğmesi (persist v15) | ✓ |
| **S24** | Site zoom hafızasını kapatınca temizle (persist v16) | ✓ |
| **S25** | İndirmede kayıt yerini sor (persist v17) | ✓ |
| **S26** | Alt+Home ana sayfa kısayolu (persist v18) | ✓ |
| **S27** | P2 merge kapısı (S21–S26) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P1_MERGE.md](SHELL_CHROME_P1_MERGE.md).

## S21 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `ShellSettings.default_zoom_factor` | `shell_settings.rs` |
| 2 | `new_tab` / `reset_active_zoom` ayarı kullanır | `lib.rs` |
| 3 | persist v13 | `s21_default_zoom_new_tab_persist_v13` |
| 4 | Ayarlar paneli | `explorer-desktop` |
| 5 | `default_zoom_stub` yasak | `verify-shell-chrome-p2-s21.mjs` |

```bash
cargo test -p lertiva-shell s21_
node scripts/verify-shell-chrome-p2-s21.mjs
```

## S22 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `remember_site_zoom` + `SiteZoomStore` | `shell_settings.rs`, `site_zoom.rs` |
| 2 | Gezinmede site zoom uygulanır | `lib.rs` |
| 3 | persist v14 `site_zoom` | `s22_site_zoom_remembered_persist_v14` |
| 4 | Ayarlar paneli | `explorer-desktop` |
| 5 | `site_zoom_stub` yasak | `verify-shell-chrome-p2-s22.mjs` |

```bash
cargo test -p lertiva-shell s22_
node scripts/verify-shell-chrome-p2-s22.mjs
```

## S23 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `show_home_button` + `navigate_home_active` | `shell_settings.rs`, `lib.rs` |
| 2 | Tauri `shell_navigate_home` | `explorer-desktop` |
| 3 | persist v15 | `s23_home_button_navigate_home_persist_v15` |
| 4 | Araç çubuğu + ayarlar | `nav-home`, `settings-show-home-button` |
| 5 | `home_button_stub` yasak | `verify-shell-chrome-p2-s23.mjs` |

```bash
cargo test -p lertiva-shell s23_
node scripts/verify-shell-chrome-p2-s23.mjs
```

## S24 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Kapatılınca `SiteZoomStore::clear` | `update_shell_settings`, `site_zoom.rs` |
| 2 | Hafıza kapalıyken gezinmede varsayılan zoom | `apply_remembered_zoom` |
| 3 | persist v16 boş `site_zoom` | `s24_remember_site_zoom_off_clears_store_persist_v16` |
| 4 | Ayarlar paneli (mevcut checkbox) | `settings-remember-site-zoom` |
| 5 | `site_zoom_clear_stub` yasak | `verify-shell-chrome-p2-s24.mjs` |

```bash
cargo test -p lertiva-shell s24_
node scripts/verify-shell-chrome-p2-s24.mjs
```

## S25 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `ask_where_to_save_each_time` + `plan_download_path` | `shell_settings.rs`, `lib.rs` |
| 2 | Tauri `destination_path` | `shell_download_active_tab` |
| 3 | persist v17 | `s25_ask_where_to_save_download_path_persist_v17` |
| 4 | Ayarlar + indirme UI | `settings-ask-where-save`, `download-save-path-prompt` |
| 5 | `ask_where_stub` yasak | `verify-shell-chrome-p2-s25.mjs` |

```bash
cargo test -p lertiva-shell s25_
node scripts/verify-shell-chrome-p2-s25.mjs
```

## S26 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `home_keyboard_shortcut` | `shell_settings.rs` |
| 2 | Alt+Home → `onHome` / `shell_navigate_home` | `shell-chrome.js`, Playwright |
| 3 | persist v18 | `s26_home_keyboard_shortcut_setting_persist_v18` |
| 4 | Ayarlar paneli | `settings-home-keyboard-shortcut` |
| 5 | `home_shortcut_stub` yasak | `verify-shell-chrome-p2-s26.mjs` |

```bash
cargo test -p lertiva-shell s26_
node scripts/verify-shell-chrome-p2-s26.mjs
```

## S27 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi + yığın | `SHELL_CHROME_P2_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p2-merge.mjs` |
| 3 | Rust kapı testi | `s27_chrome_p2_merge_docs_and_gate` |
| 4 | Deploy gate atıfı | `MERGE_DEPLOY_GATE.md` |
| 5 | `p2_merge_stub` yasak | `verify-shell-chrome-p2-s27.mjs` |

```bash
cargo test -p lertiva-shell s27_
node scripts/verify-shell-chrome-p2-s27.mjs
```
