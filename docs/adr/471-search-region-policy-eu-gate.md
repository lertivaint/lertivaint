# ADR-471: Arama bölge politikası (F6 — AB choice öncesi)

## Durum

Kabul edildi — F6.1–F6.3 katalog; **F6.2 DMA choice screen** ayrı UI fazı.

## Karar

1. `search_region_policy.rs` — `TR` / `US` / `EU` / `ROW` motor listesi.
2. Stable kanal varsayılanı Bing iken **EU ve ROW**’da varsayılan Bing **uygulanmaz** (`effective_default_search_engine` → DDG).
3. Kullanıcı ayarlardan Bing seçebilir; yalnızca **yeni profil varsayılanı** kısıtlanır (F6.3).
4. Bölge: `LERTIVAINT_REGION_ISO` (metrics ile aynı kaynak).

## F6.2 (yapılmadı)

AB DMA arama motoru seçim ekranı — bu ADR kapsam dışı; EU’da choice screen gelene kadar Bing varsayılan kapalı.

## Doğrulama

```bash
cargo test -p lertiva-shell search_region
node scripts/verify-search-provider-f6.mjs
```