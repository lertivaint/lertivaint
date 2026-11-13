# Kabuk Chrome P21 (P20 merge sonrası)

**Öncelik:** Tab tuzağı yalnızca modal diyalogda; site izinleri turu.

| Faz | Konu | Durum |
|-----|------|--------|
| **S118** | Tuzağın `dialog`+`aria-modal` koşulu + site izinleri Tab turu (persist v39) | ✓ |
| **S119** | Tur: site izinleri Shift+Tab tuzağı | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P20_MERGE.md](SHELL_CHROME_P20_MERGE.md).

## S118 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Modal rol kontrolü | `handleChromeSidePanelTabTrap` |
| 2 | Site izinleri Tab tuzağı | `shell-keyboard-tour.spec.mjs` |
| 3 | persist değişmez (v39) | `s118_chrome_p21_tab_trap_site_perms` |
| 4 | `tab_trap_site_perms_stub` yasak | `verify-shell-chrome-p21-s118.mjs` |

```bash
cargo test -p lertiva-shell s118_
node scripts/verify-shell-chrome-p21-s118.mjs
```

## S119 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Site izinleri Shift+Tab tuzağı | `shell-keyboard-tour.spec.mjs` |
| 2 | persist değişmez (v39) | `s119_chrome_p21_site_perms_shift_trap` |
| 3 | `site_perms_shift_trap_stub` yasak | `verify-shell-chrome-p21-s119.mjs` |

```bash
cargo test -p lertiva-shell s119_
node scripts/verify-shell-chrome-p21-s119.mjs
```
