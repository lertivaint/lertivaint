# Kabuk Chrome P2 (P1 merge sonrası)

**Öncelik:** ayarların davranışa bağlanması ve günlük Chrome paritesi.

| Faz | Konu | Durum |
|-----|------|--------|
| **S21** | Varsayılan zoom (yeni sekmeler + sıfırla, persist v13) | ✓ |
| **S22** | Site başına zoom hafızası (persist v14) | ✓ (bu dal) |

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
