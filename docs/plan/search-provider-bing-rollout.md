# Bing öncelikli arama — uygulama planı (Lertivaint Explorer)

Bu belge ADR-470’nin operasyonel özeti. Hukuki metinler avukat onayı gerektirir.

## Amaç

1. İlk gelir: varsayılan **Bing** + partner `PC` kodu.
2. **Mutabakat:** sayılan arama sayısı (sorgu metni saklanmadan).
3. **Teknik borç:** omnibox / NTP / öneriler aynı URL üreticisi.

## Zaman çizelgesi (fazlar, takvim değil)

```text
F1 Rust resolver + Bing enum + test        [başladı]
  → F2 UI + NTP birleştirme + deploy secret
    → F3 telemetri export + Bing mutabakat
      → F4 AB choice + Google ikinci tur
```

## Roller

| Rol | Sorumluluk |
|-----|------------|
| Ürün / mühendislik | F1–F2 kod, verify, Mac daily driver |
| İş geliştirme | Microsoft / Yahoo partner başvurusu, PC kodu |
| Hukuk | KVKK aydınlatma, varsayılan arama metni, sözleşme checklist (A maddeleri) |
| DevOps | Release secret: `LERTIVAINT_BING_PC`, kanal bayrakları |

## Ortam değişkenleri

| Değişken | Amaç |
|----------|------|
| `LERTIVAINT_BING_PC` | Bing `PC=` partner kodu (production gizli) |
| `LERTIVAINT_SEARCH_REVENUE_ENABLED` | `1` / `0` — BETA’da `0` önerilir |

## Kullanıcıya görünen hedef (F2 sonrası)

- Ayarlar → Arama motoru: **Bing (önerilen)**, DuckDuckGo, Gelişmiş (host).
- Yeni sekme araması = omnibox ile aynı motor.
- Ayarlarda kısa gelir şeffaflığı metni (C7).

## Google ikinci tur kapıları (hepsi gerekli)

- 90 günlük temiz arama trafiği + mutabakat uyumu.
- Imzalı prod + auto-update.
- Fraud oranı sağlayıcı eşiğinin altında.
- AB kullanıcıları için choice screen canlı.

## Riskler

| Risk | Azaltma |
|------|---------|
| PC kodu sızıntısı | Sadece CI secret; git yok |
| NTP DDG hardcode | F2 zorunlu |
| DefaultHost arama | Kullanıcıya kapatma / gizleme |
| Sözleşme münhasırlığı | Tek varsayılan motor hukuk incelemesi |

## İlgili dosyalar

- **Partner paketi (F3b):** [../partner/README.md](../partner/README.md)
- **Ayrıntılı faz planı:** [search-provider-bing-implementation-phases.md](./search-provider-bing-implementation-phases.md) (F1–F7, izin öncesi/sonrası GATE)
- `crates/lertiva-shell/src/search_provider.rs`
- `crates/lertiva-shell/src/shell_settings.rs` — `SearchEngine::Bing`
- `docs/adr/470-search-provider-bing-pipeline.md`