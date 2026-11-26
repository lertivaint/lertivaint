# KVKK — arama motoru ve varsayılan Bing (taslak, F2-GATE)

**Sürüm:** taslak-1 · **ADR-470:** [470-search-provider-bing-pipeline.md](../adr/470-search-provider-bing-pipeline.md)  
**Durum:** Mühendislik + ürün metinleri ile hizalı; **avukat onayı bekleniyor.**  
**Gelir payı:** Bu taslakta canlı gelir iddiası **yok** — partner anlaşması ve F4 öncesi ürün “gelir: kapalı” gösterir.

---

## 1. Kapsam

Bu bölüm, **Lertivaint Explorer** masaüstü uygulamasında:

- adres çubuğu (omnibox),
- yeni sekme arama kutusu,
- arama önerisi seçimi

üzerinden yapılan **web araması yönlendirmesini** açıklar.

---

## 2. Veri sorumlusu

| Alan | Değer |
|------|--------|
| Veri sorumlusu | _Şirket unvanı — hukuk tarafından doldurulacak_ |
| İletişim | _KVKK başvuru kanalı — TBD_ |

---

## 3. Varsayılan arama motoru ve kullanıcı seçimi

- **Stable** kanalda varsayılan önerilen motor: **Microsoft Bing** (yalnızca TR/US ve izin verilen bölgeler; AB’de varsayılan DDG — bkz. ADR-471).
- **Beta** ve diğer kanallarda varsayılan politika ürün sürüm notlarında belirtilir (çoğunlukla DuckDuckGo).
- Kullanıcı **Ayarlar → Arama motoru** üzerinden Bing, DuckDuckGo veya Gelişmiş (host) seçebilir; tercih profile kaydedilir.
- **Avrupa Ekonomik Alanı (AB):** İlk kullanımda varsayılan arama motoru seçim ekranı gösterilir (ADR-471); seçim tamamlanana kadar profil ayarlarından yalnızca DuckDuckGo seçilebilir. Seçim tamamlandıktan sonra izin verilen motorlar kullanılabilir.
- Gelişmiş (host) modunda düz metin otomatik arama URL’sine dönüştürülmez; yalnızca adres benzeri girdiler hedeflenir (uyarı metni ayarlarda gösterilir).

Ürün metinleri: `apps/explorer-desktop/ui/locales/tr.ftl` (`shell-settings-search-engine-hint`, `shell-settings-search-revenue-disclosure`).

---

## 4. İşlenen veriler (Lertivaint tarafı)

| Veri | Saklanır mı? | Amaç |
|------|----------------|------|
| Arama **sorgu metni** | **Hayır** (mutabakat v1) | — |
| Günlük **sayım** (motor, yüzey, kanal, bölge, gelir uygunluğu) | Evet, cihazda yerel dosya | Partner mutabakatı; teknik tanılama |
| Seçili arama motoru | Evet, profil ayarı | Kullanıcı tercihi |
| Ziyaret edilen **tam URL** (gezinme) | Mevcut kabuk / tarama geçmişi politikasına tabi | Tarayıcı işlevi |

Yerel metrik yolu: `~/.config/.../lertivaint/metrics/search-dispatch-*.json` (bkz. [bing-reconciliation](../runbooks/bing-reconciliation.md)).  
`LERTIVAINT_SEARCH_METRICS=1` ile kapatılabilir.

---

## 5. Üçüncü taraf (arama sağlayıcısı)

Arama isteği, kullanıcının seçtiği sağlayıcının HTTPS sitesine yönlendirilir (ör. `https://www.bing.com/search?...`).  
Sağlayıcının kendi çerez, log ve KVKK/GDPR süreçleri **kendi politikalarına** tabidir. Lertivaint, sayfa içeriğini barındırmaz.

**Partner kodu (`PC`):** Yalnızca Microsoft anlaşması sonrası production ortamında secret olarak atanır; öncesi `FORM=LERTIVAINT` / `LERTIVAINT_NTP` kullanılır ve **gelir sayımı kapalıdır**.

---

## 6. Gelir paylaşımı şeffaflığı (izin öncesi metin)

Kullanıcıya gösterilen özet (F4 öncesi):

> Microsoft gelir paylaşımı partner süreci tamamlanana kadar bu sürümde kapalıdır.

Overflow / ayarlar satırı: gelir modu **kapalı** veya **hazırlık**; canlı gelir yalnızca F4 kapısından sonra açılır (`LERTIVAINT_SEARCH_REVENUE_ENABLED` + gerçek `LERTIVAINT_BING_PC`).

Bu taslak **aktif gelir vaadi içermez.**

---

## 7. Hukuki dayanak (örnek — avukat düzeltecek)

| İşleme | Önerilen dayanak (taslak) |
|--------|---------------------------|
| Profil ayarında motor tercihi | Sözleşmenin ifası / meşru menfaat |
| Yerel aggregate sayım | Meşru menfaat / hukuki yükümlülük (mutabakat) |
| Arama yönlendirmesi | Sözleşmenin ifası |

---

## 8. İlgili haklar ve başvuru

KVKK m. 11 kapsamındaki haklar ve başvuru yöntemi, genel gizlilik politikanızla **tek metinde birleştirilmelidir**. Bu dosya yalnızca **arama alt bölümü** taslakıdır.

---

## 9. Sürüm ve onay

| Tarih | Değişiklik | Onay |
|-------|------------|------|
| 2026-11-26 | İlk taslak (F2-GATE), gelir kapalı | Mühendislik — hukuk _pending_ |

**Sonraki adım:** Hukuk incelemesi → vitrin / ayarlar “Daha fazla bilgi” linki → F4’te gelir cümlesi güncellemesi.