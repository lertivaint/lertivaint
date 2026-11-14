# Kabuk Chrome P48 — program dalga işareti (html + manifest)

`CHROME_SHELL_WAVES_PROGRAM_WAVE_ID` → `data-chrome-shell-waves-program-wave` ve `__chromeShellWaves.programWaveId`; persist v39.

| Faz | Konu |
|-----|------|
| **S199** | manifest `programWaveId` + html dataset + parity check | ✓ |
| **S200** | Tur: html + manifest | ✓ |
| **S201** | merge kapısı |

persist v39

Önkoşul: vitrin dalga 12 **#770** · [VITRIN_PRODUCT_WAVE12.md](VITRIN_PRODUCT_WAVE12.md)

```bash
node scripts/verify-shell-chrome-p48-merge.mjs
```