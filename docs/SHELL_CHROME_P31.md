# Kabuk Chrome P31 — Option A inert dalgası (kapanış)

Yan panel açıkken geri kalan kabuk **inert**; panel toggle’ları ve açık panel etkileşimde kalır (P28–P30).

| Faz | Konu | Durum |
|-----|------|--------|
| **S148** | `CHROME_SIDE_PANEL_INERT_WAVE_ID` + manifest | ✓ |
| **S149** | `verify-shell-chrome-p31-option-a.mjs` | ✓ |
| **S150** | P31 merge kapısı | ✓ |

**Önkoşul:** P19 (inert başlangıcı) … P30 **#740** on `main`.

**Wave id:** `option-a-p19-p30` (`CHROME_SIDE_PANEL_INERT_WAVE_ID`).

## Manifest (`CHROME_SIDE_PANEL_INERT_TARGETS`)

| Selector | Faz |
|----------|-----|
| `main.viewport` | P19 |
| `#integration-panel` | P19 |
| `#nav-error`, `#render-status` | P22 |
| `#find-bar` | P24 |
| `#bookmark-bar` | P25 |
| `#download-shelf-toolbar`, `#download-shelf` | P26 |
| `.tab-strip`, `#omnibox`, `#omnibox-suggestions` | P27 |
| `#nav-form-chrome`, `#nav-form-actions` | P28 |
| `#chrome-panels` | P29 |

**Dinamik (P30):** kapalı `chrome-side-panel` düğümleri inert; açık panel inert değil.

**Muaf:** `#history-panel-toggle`, `#site-permissions-toggle`, `#shell-settings-toggle`.

**Persist:** klavye v39 (dalga boyunca değişmedi).

## S149 kabul

`verify-shell-chrome-p31-option-a.mjs` · tur `P31 S149`

## S150 kabul

`verify-shell-chrome-p31-merge.mjs` · `s150_chrome_p31_merge_docs_and_gate`

```bash
node scripts/verify-shell-chrome-p31-merge.mjs
```