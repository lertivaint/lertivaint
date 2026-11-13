# Kabuk Chrome P3 (P2 merge sonrası)

**Öncelik:** klavye kısayolları ve indirme rafı paritesi.

| Faz | Konu | Durum |
|-----|------|--------|
| **S28** | Ctrl+J indirme rafı odağı (persist v19) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P2_MERGE.md](SHELL_CHROME_P2_MERGE.md).

## S28 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `downloads_shelf_keyboard_shortcut` | `shell_settings.rs` |
| 2 | Ctrl+J rafa odak; Ctrl+Shift+J indir | `main.js`, `shell-chrome.js` |
| 3 | persist v19 | `s28_downloads_shelf_shortcut_persist_v19` |
| 4 | Ayarlar paneli | `settings-downloads-shelf-shortcut` |
| 5 | `downloads_shelf_stub` yasak | `verify-shell-chrome-p3-s28.mjs` |

```bash
cargo test -p lertiva-shell s28_
node scripts/verify-shell-chrome-p3-s28.mjs
```
