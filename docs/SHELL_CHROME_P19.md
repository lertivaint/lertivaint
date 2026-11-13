# Kabuk Chrome P19 (P18 merge sonrası)

**Öncelik:** modal yan panel açıkken arka plan `inert`.

| Faz | Konu | Durum |
|-----|------|--------|
| **S112** | `syncChromeSidePanelInert` → `main` + entegrasyon aside (persist v39) | ✓ |
| **S113** | Tur: inert başlangıç / üç panel açık-kapalı | ✓ |
| **S114** | P19 merge kapısı | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P18_MERGE.md](SHELL_CHROME_P18_MERGE.md).

## S112 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `syncChromeSidePanelInert` + hedefler | `shell-chrome.js` |
| 2 | `syncChromeSidePanelA11y` zinciri | aynı dosya |
| 3 | Klavye turu (geçmiş) | `e2e/shell-keyboard-tour.spec.mjs` |
| 4 | persist değişmez (v39) | `s112_chrome_p19_side_panel_inert` |
| 5 | `side_panel_inert_stub` yasak | `verify-shell-chrome-p19-s112.mjs` |

```bash
cargo test -p lertiva-shell s112_
node scripts/verify-shell-chrome-p19-s112.mjs
```

## S113 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Başlangıç inert yok | `shell-keyboard-tour.spec.mjs` |
| 2 | Site izinleri + ayarlar açık inert | aynı dosya |
| 3 | persist değişmez (v39) | `s113_chrome_p19_inert_tour` |
| 4 | `inert_tour_stub` yasak | `verify-shell-chrome-p19-s113.mjs` |

```bash
cargo test -p lertiva-shell s113_
node scripts/verify-shell-chrome-p19-s113.mjs
```

## S114 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Merge belgesi + yığın | `SHELL_CHROME_P19_MERGE.md` |
| 2 | CI dalları | `verify-shell-chrome-p19-merge.mjs` |
| 3 | Rust kapı testi | `s114_chrome_p19_merge_docs_and_gate` |
| 4 | Deploy gate atıfı | `MERGE_DEPLOY_GATE.md` |
| 5 | `p19_merge_stub` yasak | `verify-shell-chrome-p19-s114.mjs` |

```bash
cargo test -p lertiva-shell s114_
node scripts/verify-shell-chrome-p19-s114.mjs
```
