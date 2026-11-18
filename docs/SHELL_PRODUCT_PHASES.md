# Explorer ürün fazları (Mac vitrin)

Her faz: dal `cursor/explorer-p{N}-*-7ba5` → PR → CI → auto-merge → `main` deploy.

| Faz | Dalga (örnek) | Hedef | Durum |
|-----|----------------|-------|-------|
| P0 | `0.0.29-p0-i18n-gate` | Big Sur TLA + i18n engine gate | PR [#831](https://github.com/lertivaint/lertivaint/pull/831) |
| P1 | `0.0.30-p1-shell-polish` | NTP skin, newtab URL modeli, omnibox | hazırlanıyor |
| P2 | `0.0.31-p2-cef-min` | CEF stage, gerçek HTTPS | plan |
| P3 | `0.0.32-p3-osr` | OSR / çoklu origin | plan |

Mac kurulum: `bash scripts/mac-vitrin-ship-027-now.sh` (dalga adı script çıktısında).