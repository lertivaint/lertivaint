# Kabuk Chrome P43 — dalga manifest paket kimliği

`CHROME_SHELL_WAVES_MANIFEST_ID` → `data-chrome-shell-waves-manifest` ve `__chromeShellWaves.manifestId`; persist v39.

| Faz | Konu |
|-----|------|
| **S184** | sabit + manifest `manifestId` + dataset | ✓ |
| **S185** | Tur: html + `__chromeShellWaves` | ✓ |
| **S186** | merge kapısı |

persist v39

Önkoşul: vitrin dalga 7 **#759** · [VITRIN_PRODUCT_WAVE7.md](VITRIN_PRODUCT_WAVE7.md)

```bash
node scripts/verify-shell-chrome-p43-merge.mjs
```