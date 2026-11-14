# Kabuk Chrome P45 — snapshot dalga işareti (html + manifest)

`CHROME_SHELL_WAVES_SNAPSHOT_WAVE_ID` → `data-chrome-shell-waves-snapshot-wave` ve `__chromeShellWaves.snapshotWaveId`; persist v39.

| Faz | Konu |
|-----|------|
| **S190** | manifest `snapshotWaveId` + html dataset | ✓ |
| **S191** | Tur: html + manifest + snapshot html | ✓ |
| **S192** | merge kapısı |

persist v39

Önkoşul: vitrin dalga 9 **#763** · [VITRIN_PRODUCT_WAVE9.md](VITRIN_PRODUCT_WAVE9.md)

```bash
node scripts/verify-shell-chrome-p45-merge.mjs
```