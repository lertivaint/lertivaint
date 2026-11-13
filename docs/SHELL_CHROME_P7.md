# Kabuk Chrome P7 (P6 merge sonrası)

**Öncelik:** klavye turu ile kalan P3 kısayol paritesi.

| Faz | Konu | Durum |
|-----|------|--------|
| **S56** | Tur: Ctrl+Shift+E site izinleri + kapı (persist v39) | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P6_MERGE.md](SHELL_CHROME_P6_MERGE.md).

## S56 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Tur P7 işaretçisi | `e2e/shell-keyboard-tour.spec.mjs` |
| 2 | Ctrl+Shift+E panel + IPC | aynı spec |
| 3 | Kapalı ayar → panel açılmaz | `P7 S56 shortcut setting gates` |
| 4 | persist değişmez (v39) | `s56_chrome_p7_keyboard_tour_site_permissions` |
| 5 | `keyboard_tour_p7_stub` yasak | `verify-shell-chrome-p7-s56.mjs` |

```bash
cargo test -p lertiva-shell s56_
node scripts/verify-shell-chrome-p7-s56.mjs
```
