# Kabuk Chrome P47 — parity dalga işareti (html + manifest)

`CHROME_SHELL_WAVES_PARITY_WAVE_ID` → `data-chrome-shell-waves-parity-wave` ve `__chromeShellWaves.parityWaveId`; persist v39.

| Faz | Konu |
|-----|------|
| **S196** | manifest `parityWaveId` + html dataset + parity check | ✓ |
| **S197** | Tur: html + manifest | ✓ |
| **S198** | merge kapısı |

persist v39

Önkoşul: vitrin dalga 11 **#767** · [VITRIN_PRODUCT_WAVE11.md](VITRIN_PRODUCT_WAVE11.md)

```bash
node scripts/verify-shell-chrome-p47-merge.mjs
```