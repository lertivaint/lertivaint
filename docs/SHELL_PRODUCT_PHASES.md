# Explorer ürün fazları (Mac vitrin)

Her faz: dal `cursor/explorer-p{N}-*-7ba5` → PR → CI → auto-merge → `main` deploy.

| Faz | Dalga (örnek) | Hedef | Durum |
|-----|----------------|-------|-------|
| P0 | `0.0.29-p0-i18n-gate` | Big Sur TLA + i18n engine gate | **main** (#831) |
| P1 | `0.0.30-p1-shell-polish` | NTP skin, newtab URL modeli, omnibox | **main** (#832) |
| P2 | `0.0.31-p2-vitrin-https` | Vitrin WebKit iframe HTTPS (example.com vb.) | **main** (#836) |
| P3.1 | `0.0.32-p3-cef-stage` | CEF manifest diag, startup OSR sync, `cefReady` banner | **main** (#837) |
| P3.2 | `0.0.33-p3-tab-ipc` | Tab probe, launch-trace, vitrin 0.0.33 ship | **tamam** (Mac doğrulandı) |
| P3.3 | (R3) | `mac-r3-cef-pipeline` + OSR, CEF hazır banner | **sırada** |

Mac kurulum ( **git pull kullanmayın** — merge çakışması yapar):

```bash
bash scripts/mac-vitrin-ship-027-now.sh
```

Sekme IPC (P3.2):

```bash
bash scripts/mac-explorer-launch-trace.sh
# Web Inspector: await window.__TAURI__.core.invoke('shell_tab_probe_new')
```

Yarım merge varsa önce: `bash scripts/mac-git-sync-main-for-ship.sh`