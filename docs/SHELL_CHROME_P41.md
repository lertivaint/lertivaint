# Kabuk Chrome P41 — tur dalga işareti (html + manifest)

`CHROME_SHELL_WAVES_TOUR_WAVE_ID` → `data-chrome-shell-waves-tour-wave` ve `__chromeShellWaves.tourWaveId`; persist v39.

| Faz | Konu |
|-----|------|
| **S178** | sabit + manifest `tourWaveId` + dataset | ✓ |
| **S179** | Tur: html + `__chromeShellWaves` | ✓ |
| **S180** | merge kapısı |

persist v39

Önkoşul: vitrin dalga 5 **#755** · [VITRIN_PRODUCT_WAVE5.md](VITRIN_PRODUCT_WAVE5.md)

```bash
node scripts/verify-shell-chrome-p41-merge.mjs
```