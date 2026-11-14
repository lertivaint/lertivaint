# Kabuk Chrome P33 — yan panel canlı bölge duyurusu

Yan panel açılıp kapanırken `#chrome-side-panel-announcer` (`aria-live=polite`) Fluent ile güncellenir (persist v39).

| Faz | Konu |
|-----|------|
| **S154** | `syncChromeSidePanelAnnouncer` + DOM düğümü | ✓ |
| **S155** | Tur: üç panel | ✓ |
| **S156** | merge kapısı |

persist v39

Önkoşul: P32 **#743** · [SHELL_CHROME_P32.md](SHELL_CHROME_P32.md)

```bash
node scripts/verify-shell-chrome-p33-merge.mjs
```