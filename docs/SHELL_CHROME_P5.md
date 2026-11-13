# Kabuk Chrome P5 (P4 merge sonrası)

**Öncelik:** kısayol ayarlanabilirliği ve klavye paritesi.

| Faz | Konu | Durum |
|-----|------|--------|
| **S43** | Ctrl+Shift+J “sayfayı indir” kısayolu ayarı (persist v32) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P4_MERGE.md](SHELL_CHROME_P4_MERGE.md).

## S43 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `active_download_keyboard_shortcut` | `shell_settings.rs` |
| 2 | Ctrl+Shift+J + ayar kapalıyken yok say | `main.js` |
| 3 | persist v32 | `s43_active_download_keyboard_shortcut_persist_v32` |
| 4 | Ayarlar paneli | `settings-active-download-shortcut` |
| 5 | `active_download_keyboard_shortcut_stub` yasak | `verify-shell-chrome-p5-s43.mjs` |

```bash
cargo test -p lertiva-shell s43_
node scripts/verify-shell-chrome-p5-s43.mjs
```
