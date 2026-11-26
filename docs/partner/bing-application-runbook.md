# Bing / Yahoo arama partner başvurusu (B4)

**Amaç:** İş geliştirmenin Microsoft veya yetkili Yahoo distribütör kanalı üzerinden başvuru yapması.  
Mühendislik bu runbook’u ve exhibit’i sağlar; **gönderim insan adımıdır**.

## Ön koşullar

1. [bing-product-one-pager.md](./bing-product-one-pager.md) — MAU ve iletişim doldurulmuş.
2. [bing-technical-exhibit-v1.md](./bing-technical-exhibit-v1.md) — güncel URL şablonu.
3. [bing-application-checklist.csv](./bing-application-checklist.csv) — B1–B5 `done`, A maddeleri hukuk ile ilerliyor.
4. Repo verify:

   ```bash
   node scripts/verify-search-provider-f3b.mjs
   ```

## Önerilen ekler (PDF veya e-posta)

| Ek | Kaynak |
|----|--------|
| Ürün özeti | `bing-product-one-pager.md` → PDF |
| Teknik exhibit | `bing-technical-exhibit-v1.md` |
| Gizlilik / şeffaflık | [privacy-search-tr.md](../legal/privacy-search-tr.md) + UI `locales/*.ftl` |
| Ekran görüntüsü | Ayarlar → Arama motoru + overflow gelir şeridi |

## Başvuru adımları (şablon)

1. Partner program portalına giriş veya distribütör e-posta hattı açılır (şirket hesabı).
2. Ürün tanımı: masaüstü tarayıcı, macOS, varsayılan Bing (stable).
3. Teknik exhibit eklenir; `FORM=LERTIVAINT` / `LERTIVAINT_NTP` staging tanımlanır.
4. Test cihazı / bölge: TR öncelik; metriklerde `LERTIVAINT_REGION_ISO`.
5. **Test `PC` kodu** talebi — [bing-staging-pc-request.md](./bing-staging-pc-request.md) şablonu.
6. Ticket / vaka numarası `bing-application-checklist.csv` satır D2’ye yazılır.

## Başvuru sonrası (mühendislik)

| Olay | Aksiyon |
|------|---------|
| Staging `PC` geldi | Sadece staging ortam secret; prod değil |
| Production `PC` + sözleşme | F4: `LERTIVAINT_BING_PC` + `LERTIVAINT_SEARCH_REVENUE_ENABLED=1` |
| Mutabakat dosyası | [bing-reconciliation.md](../runbooks/bing-reconciliation.md) |

## Red / bekleme

- Trafik kanıtı istenirse: F3 metrik export (sorgu yok) + operatör CSV.
- Ürün değişikliği istenirse: ADR-470 + exhibit v2 PR.

**Durum alanı:** Checklist `D2` = `pending` kalır ta ki iş geliştirme gönderimi işaretleyene kadar.