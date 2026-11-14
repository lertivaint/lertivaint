# Kabuk Chrome P34 — yan panel toggle `aria-haspopup`

Üç panel düğmesi modal yan panel açtığı için `aria-haspopup="dialog"`; duyurucu inert hedeflerinden muaf (persist v39).

| Faz | Konu |
|-----|------|
| **S157** | `syncChromeSidePanelToggleHasPopup` + announcer muafiyeti | ✓ |
| **S158** | Tur: üç toggle | ✓ |
| **S159** | merge kapısı |

persist v39

Önkoşul: P33 **#744** · [SHELL_CHROME_P33.md](SHELL_CHROME_P33.md)

```bash
node scripts/verify-shell-chrome-p34-merge.mjs
```