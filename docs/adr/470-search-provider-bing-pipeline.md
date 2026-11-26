# ADR-470: Anlaşmalı arama — Bing öncelikli pipeline (E7)

## Durum

Kabul edildi — Faz F1 uygulama başlangıcı.

## Bağlam

Lertivaint Explorer şu an aramayı DuckDuckGo / host moduna yönlendiriyor; gelir paylaşımı ve partner kimliği yok. Hedef: **önce Bing** ile sayılan arama + mutabakat altyapısı; hacim kanıtından sonra Google / bölgesel ikinci tur.

## Karar

1. **Tek resolver:** `crates/lertiva-shell/src/search_provider.rs` + `resolve_omnibox_input` (omnibox); NTP/suggestion sonraki alt fazlarda aynı API.
2. **Partner kimliği:** `LERTIVAINT_BING_PC` ortam değişkeni (secret; CI/release inject). Yoksa `FORM=LERTIVAINT` (gelir sayılmaz).
3. **Gelir kapısı:** `LERTIVAINT_SEARCH_REVENUE_ENABLED` veya `PC` varlığı.
4. **Telemetri v1:** `record_search_dispatch` — sayaç, sorgu metni yok.
5. **Varsayılan motor:** Prod imzalı kanalda `SearchEngine::Bing` (F2); BETA’da kullanıcı `DuckDuckGo` / `DefaultHost` kalabilir.
6. **Hukuk:** KVKK aydınlatma + varsayılan arama şeffaflığı (ADR-470 exhibit C); sözleşme imzası F3’ten önce zorunlu.

## Faz planı

| Faz | Çıktı | Kapı |
|-----|--------|------|
| **F1** (bu ADR) | `search_provider`, `SearchEngine::Bing`, testler, verify script | `cargo test -p lertiva-shell` |
| **F2** | UI select + NTP aynı resolver; varsayılan Bing prod; `LERTIVAINT_BING_PC` deploy doc | Gizlilik metni taslağı (TR) |
| **F3** | Günlük aggregate export; Bing mutabakat CSV karşılaştırma | İmzalı anlaşma + PC canlı |
| **F4** | AB choice screen; opsiyonel Google catalog | MAU / fraud audit geçişi |

### F2 görev listesi

- [ ] `index.html` — `settings-search-engine` → Bing seçeneği
- [ ] `ntp-start.js` / `start.html` — hardcoded DDG kaldır (`build_search_url` Tauri invoke veya boot config)
- [x] `docs/DEPLOY.md` — `LERTIVAINT_BING_PC`, `LERTIVAINT_SEARCH_REVENUE_ENABLED`
- [ ] İlk kurulum: prod → varsayılan Bing

### F3 görev listesi

- [ ] Persist aggregate (profil dışı) + rotation
- [ ] Operatör runbook: mutabakat sapması

### F4 görev listesi

- [ ] Bölge politikası (`Geo` + motor listesi)
- [ ] Google `SearchProvider` şablonu (contract ayrı ADR)

## Teknik referans

- Modül: `crates/lertiva-shell/src/search_provider.rs`
- Sözleşme stamp: `SEARCH_PROVIDER_BING_PIPELINE_CONTRACT`
- Verify: `node scripts/verify-search-provider-bing-pipeline.mjs`
- Rollout plan (TR): `docs/plan/search-provider-bing-rollout.md`
- **Uygulama fazları (ayrıntılı):** `docs/plan/search-provider-bing-implementation-phases.md`
- **Partner hazırlık (F3b):** `docs/partner/README.md`
- **KVKK arama taslağı (F2-GATE):** `docs/legal/privacy-search-tr.md`

## Alternatifler (reddedildi)

- **Önce Google:** Kapı eşiği yüksek; ürün henüz partner-ready değil.
- **Sadece DDG:** Gelir modeli zayıf; dağıtım öğrenimi yok.
- **Kendi indeks:** E7 kapsam dışı.

## Doğrulama

```bash
cargo test -p lertiva-shell search_provider
node scripts/verify-search-provider-bing-pipeline.mjs
```