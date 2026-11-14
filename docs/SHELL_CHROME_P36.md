# Kabuk Chrome P36 — yan panel a11y dalgası (kapanış)

P32–P35 yan panel erişilebilirlik yüzeyi; Option A inert dalgası (P31) ile birlikte persist v39.

| Faz | Konu | Durum |
|-----|------|--------|
| **S163** | `CHROME_SIDE_PANEL_A11Y_WAVE_ID` + manifest | ✓ |
| **S164** | `verify-shell-chrome-p36-a11y-wave.mjs` | ✓ |
| **S165** | P36 merge kapısı | ✓ |

**Önkoşul:** P32 … P35 **#746** on `main`.

**Wave id:** `side-panel-a11y-p32-p35` (`CHROME_SIDE_PANEL_A11Y_WAVE_ID`).

## Manifest

| Öğe | Faz |
|-----|-----|
| `CHROME_A11Y_THEME_SIDE_PANEL` / `data-chrome-a11y-theme` | P32 |
| `#chrome-side-panel-announcer` / `syncChromeSidePanelAnnouncer` | P33 |
| `aria-haspopup="dialog"` / `syncChromeSidePanelToggleHasPopup` | P34 |
| `aria-keyshortcuts` / `syncChromeSidePanelToggleKeyShortcuts` | P35 |

**Muaf (inert):** `.skip-link`, `#chrome-side-panel-announcer`.

**Persist:** v39 (dalga boyunca değişmedi).

## S164 kabul

`verify-shell-chrome-p36-a11y-wave.mjs` · tur `P36 S164`

## S165 kabul

`verify-shell-chrome-p36-merge.mjs` · `s165_chrome_p36_merge_docs_and_gate`

```bash
node scripts/verify-shell-chrome-p36-merge.mjs
```