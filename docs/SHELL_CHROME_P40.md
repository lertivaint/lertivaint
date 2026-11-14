# Kabuk Chrome P40 — shell dalga tur manifesti

`CHROME_SHELL_WAVES_MANIFEST` → `window.__chromeShellWaves` (her dalga senkronunda); persist v39.

| Faz | Konu |
|-----|------|
| **S175** | `publishChromeShellWavesForTour` + manifest | ✓ |
| **S176** | Tur: `__chromeShellWaves` | ✓ |
| **S177** | merge kapısı |

persist v39

Önkoşul: vitrin dalga 4 **#753** · [VITRIN_PRODUCT_WAVE4.md](VITRIN_PRODUCT_WAVE4.md)

```bash
node scripts/verify-shell-chrome-p40-merge.mjs
```