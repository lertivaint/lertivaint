# Kabuk Chrome P42 — dalga işaretleri sync sürümü (html)

`CHROME_SIDE_PANEL_WAVE_MARKERS_SYNC` → `data-chrome-side-panel-wave-markers-sync`; persist v39.

| Faz | Konu |
|-----|------|
| **S181** | dataset `chromeSidePanelWaveMarkersSync` | ✓ |
| **S182** | Tur: açılış + panel açıkken html / manifest | ✓ |
| **S183** | merge kapısı |

persist v39

Önkoşul: vitrin dalga 6 **#757** · [VITRIN_PRODUCT_WAVE6.md](VITRIN_PRODUCT_WAVE6.md)

```bash
node scripts/verify-shell-chrome-p42-merge.mjs
```