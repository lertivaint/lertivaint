# Kabuk Chrome P9 (P8 merge sonrası)

**Öncelik:** ayarlar paneli kaydet / düzen UX.

| Faz | Konu | Durum |
|-----|------|--------|
| **S76** | Kaydet eylemleri fieldset (persist v39) | ✓ (bu dal) |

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
