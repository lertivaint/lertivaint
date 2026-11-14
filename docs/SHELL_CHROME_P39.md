# Kabuk Chrome P39 — dalga işaretleri a11y senkronu

`syncChromeSidePanelWaveMarkers` her `syncChromeSidePanelA11y` çağrısında; panel açıkken dalga id’leri korunur (persist v39).

| Faz | Konu |
|-----|------|
| **S172** | `CHROME_SIDE_PANEL_WAVE_MARKERS_SYNC` + sync zinciri | ✓ |
| **S173** | Tur: panel açıkken dalga id | ✓ |
| **S174** | merge kapısı |

persist v39

Önkoşul: vitrin dalga 3 **#751** · [VITRIN_PRODUCT_WAVE3.md](VITRIN_PRODUCT_WAVE3.md)

```bash
node scripts/verify-shell-chrome-p39-merge.mjs
```