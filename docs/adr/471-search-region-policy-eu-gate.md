# ADR-471: Arama bölge politikası (F6 — AB choice öncesi)

## Durum

Kabul edildi — F6.1–F6.3 katalog; **F6.2 DMA choice screen** iskelet (Tauri + minimal dialog).

## Karar

1. `search_region_policy.rs` — `TR` / `US` / `EU` / `ROW` motor listesi.
2. Stable kanal varsayılanı Bing iken **EU ve ROW**’da varsayılan Bing **uygulanmaz** (`effective_default_search_engine` → DDG).
3. Kullanıcı ayarlardan Bing seçebilir; yalnızca **yeni profil varsayılanı** kısıtlanır (F6.3).
4. Bölge: `LERTIVAINT_REGION_ISO` (metrics ile aynı kaynak).

## F6.2 (iskelet ✓)

`search_eu_choice.rs`, `eu_search_engine_choice_completed`, `shell_eu_search_choice_status` / `shell_complete_eu_search_choice`, `#chrome-eu-search-choice`. İlk açılışta AB (`is_eu_jurisdiction`) seçim zorunlu; tamamlanana kadar `required: true`. Tam DMA/Chrome parity polish ayrı dal olabilir.

## Doğrulama

```bash
cargo test -p lertiva-shell search_region
node scripts/verify-search-provider-f6.mjs
```