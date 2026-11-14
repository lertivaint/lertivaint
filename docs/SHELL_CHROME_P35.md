# Kabuk Chrome P35 — yan panel toggle `aria-keyshortcuts`

Geçmiş, site izinleri ve ayarlar düğmelerinde klavye kısayolları (`Control+H`, `Control+Shift+E`, `Control+,`); ayar kapalıysa öznitelik kaldırılır (persist v39).

| Faz | Konu |
|-----|------|
| **S160** | `syncChromeSidePanelToggleKeyShortcuts` | ✓ |
| **S161** | Tur + P7 S60 gate | ✓ |
| **S162** | merge kapısı |

persist v39

Önkoşul: P34 **#745** · [SHELL_CHROME_P34.md](SHELL_CHROME_P34.md)

```bash
node scripts/verify-shell-chrome-p35-merge.mjs
```