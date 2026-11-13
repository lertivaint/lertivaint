# Kabuk Chrome P2 (P1 merge sonrası)

**Öncelik:** ayarların davranışa bağlanması ve günlük Chrome paritesi.

| Faz | Konu | Durum |
|-----|------|--------|
| **S21** | Varsayılan zoom (yeni sekmeler + sıfırla, persist v13) | ✓ (bu dal) |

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
