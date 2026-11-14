# Kabuk Chrome P44 — dalga tur anlık görüntüsü

`chromeShellWavesSnapshotForTour` → `window.__chromeShellWavesSnapshot` (html + manifest parity); persist v39.

| Faz | Konu |
|-----|------|
| **S187** | snapshot yayınlayıcı + tur günlüğü | ✓ |
| **S188** | Tur: snapshot id + manifest/html parity | ✓ |
| **S189** | merge kapısı |

persist v39

Önkoşul: vitrin dalga 8 **#761** · [VITRIN_PRODUCT_WAVE8.md](VITRIN_PRODUCT_WAVE8.md)

```bash
node scripts/verify-shell-chrome-p44-merge.mjs
```