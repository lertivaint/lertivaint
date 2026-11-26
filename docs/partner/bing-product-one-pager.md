# Lertivaint Explorer — Bing arama partner özeti (B1)

**Sürüm:** F3b · **Kontrat:** `search-provider-bing-pipeline-v1`  
**Durum:** Başvuru öncesi — rakamlar iş geliştirme tarafından doldurulacak.

## Ürün

- **Ad:** Lertivaint Explorer — masaüstü tarayıcı (Chromium/CEF tabanlı kabuk, macOS öncelikli günlük sürücü).
- **Dağıtım:** İmzalı DMG / auto-update kanalı (`stable`, `beta`); Linux geliştirme ve CI.
- **Varsayılan arama (stable):** Microsoft Bing (kullanıcı ayarlardan DDG veya gelişmiş host moduna geçebilir).

## Pazar ve kullanıcı (doldurulacak)

| Alan | Değer (TBD) |
|------|-------------|
| İlk hedef bölge | Türkiye + genişleme (TR öncelik) |
| Platform | macOS (Apple Silicon + Intel); Windows/Linux yol haritası |
| MAU hedefi (12 ay) | _iş geliştirme_ |
| DAU / arama oturumu | _iş geliştirme_ |
| Kurumsal / tüketici | Tüketici öncelik; kurumsal politika kabuğu (Faz 5+) |

## Teknik hazırlık (mühendislik — mevcut)

- Tek resolver: omnibox, yeni sekme, öneri aynı URL üreticisi (`resolve_omnibox_input`).
- Partner `PC=` yalnızca production secret (`LERTIVAINT_BING_PC`); repoda sahte kod yok.
- Gelir kapısı: `SearchRevenueMode` — izin öncesi **Off/Staging**, canlıda **Live**.
- Günlük aggregate mutabakat: `search_dispatch_metrics` + runbook ([bing-reconciliation.md](../runbooks/bing-reconciliation.md)).
- Kullanıcıya görünür şeffaflık: ayarlar + overflow “gelir: kapalı / hazırlık”.

## İş hedefi

1. Sayılan arama trafiği + mutabakat uyumu.
2. Varsayılan Bing ile sürdürülebilir gelir payı (sözleşme sonrası F4).
3. 90 gün temiz trafik sonrası Google / bölgesel ikinci tur değerlendirmesi (F7 GATE).

## Ekler

- Teknik exhibit: [bing-technical-exhibit-v1.md](./bing-technical-exhibit-v1.md)
- Başvuru checklist: [bing-application-checklist.csv](./bing-application-checklist.csv)

**İletişim:** _iş geliştirme e-posta / şirket unvanı — TBD_