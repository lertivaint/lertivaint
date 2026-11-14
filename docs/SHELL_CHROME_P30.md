# Kabuk Chrome P30 (P29 merge sonrası)

**Öncelik:** Kapalı yan paneller + entegrasyon aside — açık panel dışında inert.

| Faz | Konu | Durum |
|-----|------|--------|
| **S145** | `syncChromeSidePanelInert` gizli paneller (persist v39) | ✓ |
| **S146** | Tur: üç panelde | ✓ |
| **S147** | P30 merge kapısı | ✓ |

**Önkoşul:** [SHELL_CHROME_P29.md](SHELL_CHROME_P29.md) · main **#739**.

## S145 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Kapalı `.chrome-side-panel` inert; açık panel değil | `shell-chrome.js` |
| 2 | `#integration-panel` (statik hedef) | `CHROME_SIDE_PANEL_INERT_TARGETS` |
| 3 | Klavye turu (geçmiş) | `e2e` |
| 4 | `inert_hidden_panels_stub` yasak | `verify-shell-chrome-p30-s145.mjs` |

```bash
cargo test -p lertiva-shell s145_
node scripts/verify-shell-chrome-p30-s145.mjs
```

## S146 kabul

`P30 S146` tur · `verify-shell-chrome-p30-s146.mjs`

## S147 kabul

`verify-shell-chrome-p30-merge.mjs` · persist v39