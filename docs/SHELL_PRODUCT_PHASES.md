# Explorer ürün fazları (Mac vitrin)

Her faz: dal `cursor/explorer-p{N}-*-7ba5` → PR → CI → auto-merge → `main` deploy.

| Faz | Dalga (örnek) | Hedef | Durum |
|-----|----------------|-------|-------|
| P0 | `0.0.29-p0-i18n-gate` | Big Sur TLA + i18n engine gate | **main** (#831) |
| P1 | `0.0.30-p1-shell-polish` | NTP skin, newtab URL modeli, omnibox | **main** (#832) |
| P2 | `0.0.31-p2-vitrin-https` | Vitrin WebKit iframe HTTPS (example.com vb.) | **main** (#836) |
| P3 | `0.0.32-p3-cef-stage` | CEF manifest diag, startup OSR sync, `cefReady` banner | PR açılıyor |

Mac kurulum ( **git pull kullanmayın** — merge çakışması yapar):

```bash
bash scripts/mac-vitrin-ship-027-now.sh
```

Yarım merge varsa önce: `bash scripts/mac-git-sync-main-for-ship.sh`