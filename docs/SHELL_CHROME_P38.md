# Kabuk Chrome P38 — yan panel dalga işaretleri

Başlangıçta `data-chrome-side-panel-inert-wave` + `data-chrome-side-panel-a11y-wave`; üç panel kapat Escape turu (persist v39).

| Faz | Konu |
|-----|------|
| **S169** | `syncChromeSidePanelWaveMarkers` | ✓ |
| **S170** | Tur: dalga id + kapat Escape (üç panel) | ✓ |
| **S171** | merge kapısı |

persist v39

Önkoşul: vitrin dalga 2 **#749** · [VITRIN_PRODUCT_WAVE2.md](VITRIN_PRODUCT_WAVE2.md)

```bash
node scripts/verify-shell-chrome-p38-merge.mjs
```