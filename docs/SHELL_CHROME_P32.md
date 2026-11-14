# Kabuk Chrome P32 — yan panel a11y teması

Yan panel açıkken kök `data-chrome-a11y-theme="side-panel-focus-v1"` + güçlendirilmiş `:focus-visible`; skip-link inert değil (persist v39).

| Faz | Konu |
|-----|------|
| **S151** | `syncChromeSidePanelA11yTheme` + skip-link muafiyeti | ✓ |
| **S152** | Tur: üç panel | ✓ |
| **S153** | merge kapısı |

persist v39

Önkoşul: P31 **#741** · [SHELL_CHROME_P31.md](SHELL_CHROME_P31.md)

```bash
node scripts/verify-shell-chrome-p32-merge.mjs
```