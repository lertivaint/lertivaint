# Kabuk Chrome P8 (P7 merge sonrası)

**Öncelik:** ayarlar paneli kısayol UX.

| Faz | Konu | Durum |
|-----|------|--------|
| **S70** | Ayarlarda kısayol grubu (`fieldset`) (persist v39) | ✓ (bu dal) |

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
