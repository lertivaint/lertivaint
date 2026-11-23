# CPF-8 UD — Uygulama içi dock / F12 tek yerden (%100)

Rakip UX bandı: **~10–20%** (ayarlar opt-in + harici tarayıcı / ayrı pencere birincil) → **100%** (araç çubuğu + F12 + Ayarlar → aynı dock).

| Faz | Kontrat | Çıktı |
|-----|---------|--------|
| UD-0 | `cpf8-ud-unified-dock-entry-100-v1` | Rubrik + fixture |
| UD-1 | toolbar `shell-page-devtools-toolbar` | F12 ile aynı `mountDock` |
| UD-2 | Settings `devtools-open-page` | `shell_open_page_devtools` değil — dock |

Varsayılan bayraklar: `LERTIVAINT_DEVTOOLS_UNIFIED_DOCK_TOOLBAR`, `LERTIVAINT_DEVTOOLS_UNIFIED_DOCK_SETTINGS_PRIMARY` (kapatmak için `0`).

Doğrulama: `node scripts/verify-cpf8-ud0-unified-dock-entry.mjs` (zincir: `pml1` → `ud0`).

Pop-out: dock içi **Ayrı pencerede aç** — ikincil yol; birincil giriş dock kalır.