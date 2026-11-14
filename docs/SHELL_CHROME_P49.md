# Kabuk Chrome P49 — program dalga snapshot (panel açık)

History paneli açıkken `__chromeShellWavesSnapshot.programOk` + `programWaveId`; persist v39.

| Faz | Konu |
|-----|------|
| **S202** | snapshot `programWaveId` / `programOk` | ✓ |
| **S203** | Tur: panel açık html + snapshot | ✓ |
| **S204** | merge kapısı |

persist v39

Önkoşul: Chrome P48 merge — [SHELL_CHROME_P48_MERGE.md](SHELL_CHROME_P48_MERGE.md)

```bash
node scripts/verify-shell-chrome-p49-merge.mjs
```