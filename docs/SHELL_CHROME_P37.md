# Kabuk Chrome P37 — yan panel kapat `aria-keyshortcuts`

Üç panelin kapat düğmesinde `aria-keyshortcuts="Escape"` (`syncChromeSidePanelCloseKeyShortcuts`); P36 a11y dalgası sonrası (persist v39).

| Faz | Konu |
|-----|------|
| **S166** | `syncChromeSidePanelCloseKeyShortcuts` | ✓ |
| **S167** | Tur: geçmiş panel kapat | ✓ |
| **S168** | merge kapısı |

persist v39

Önkoşul: P36 **#747** · [SHELL_CHROME_P36.md](SHELL_CHROME_P36.md)

```bash
node scripts/verify-shell-chrome-p37-merge.mjs
```