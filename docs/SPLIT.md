# Repo split planı (Faz 5)

Bu depo bugün tek parça; üretimda **çekirdek public**, **entegrasyonlar private** hedeflenir. Uygulama henüz taşınmadı — bu dosya sınır ve doğrulama listesi.

## Public (`lertivaint-core` — önerilen)

| Yol | Açıklama |
|-----|----------|
| `crates/lertiva-core` | IPC, OSR, process model |
| `crates/lertiva-policy` | Politika |
| `crates/lertiva-net` | Ağ trait’leri |
| `crates/lertiva-shell` | Tab / omnibox |
| `crates/lertiva-bridge` | Renderer host |
| `crates/lertiva-renderer` | Renderer lib |
| `crates/lertiva-integration-http` | HTTP handlers (OSS) |
| `crates/lertiva-integration-store` | Paging / store helpers |
| `apps/explorer-renderer` | Renderer binary |
| `apps/explorer-desktop` | Tauri kabuk |
| `docs/adr/` | ADR |
| `docs/STRATEGY.md`, `docs/ROADMAP.md`, `docs/ARCHITECTURE.md` | Üst plan |
| `.github/workflows/` | CI |

## Private (`lertivaint-integrations` — önerilen)

| Yol | Açıklama |
|-----|----------|
| `integrations/lertiva-zip` | Zip ürün adaptörü |
| `integrations/lertica-arc` | Arc ürün adaptörü |
| `integrations/lertiva-page` | Page adaptörü |
| `integrations/lertiva-bootstrap` | Hub wiring |
| `testdata/integrations/` | Ürün fixture’ları (opsiyonel public örnek) |
| Müşteri `LERTIVAINT_OBJECT_STORE_URL` secret’ları | Forge’da değil, deploy ortamında |

## Geçiş sırası (özet)

1. Entegrasyonları path dependency ile tüketmeye devam (bugünkü monorepo).
2. Public crate’leri semver yayınla; private repo `git` veya registry pin kullanır.
3. CI: public repo tam matris; private repo ürün smoke + staging servisleri.

Doğrulama:

- `node scripts/verify-split-layout.mjs` — SPLIT.md tablo yolları
- `node scripts/verify-split-manifest.mjs` — tüm tracked dosyalar sınıflı (`docs/split-manifest.json`)
- `node scripts/split-export-plan.mjs` — dry-run: `dist/split-export-plan.json`
- `node scripts/split-filter-repo-plan.mjs` — `dist/split-*-filter-repo.sh` (ADR-038)
- `node scripts/split-push-remote-plan.mjs` — push runbook under dist/ (ADR-040, gitignored)
- CI: `split-filter-rehearsal`, `split-push-remote` workflows (ADR-043/044)
