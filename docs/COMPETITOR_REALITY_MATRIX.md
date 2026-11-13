# Rakip gerçekliği — yüzde özeti

Üç ölçek **aynı şeyi ölçmez**. Rakiple yarışırken **Ölçek D**’ye bakın; CI kapıları için **PF + C**.

| Ölçek | Ne ölçer? | Bizim durum (dal `#545`) | Chrome/Firefox’a göre |
|-------|-----------|--------------------------|------------------------|
| **PF + UD** | Ürün planı (B1–B13, UD0–7.8, PF16) | **~98%** — B7 forge secret + `main` merge kaldı | Ürün tanımı içi |
| **C1–C13** | Rakip **kod sözleşmesi** (dar MVP + verify) | **100%** (13/13 yeşil) | Tanımlı alt küme = “%100” |
| **D (gerçek özellik)** | Mağaza, tam MV3, native mobil, bulut sync, WPT | Aşağıdaki tablo | **~42%** ağırlıklı orta |

## Ölçek D — boyut boyut (tahmini)

| Boyut | D % | Tamamlamamız gereken (rakibe göre) |
|-------|-----|-------------------------------------|
| Çekirdek / IPC | ~80 | Policy genişletme, perf |
| Kabuk günlük sürücü | ~55 | Yer imleri UI, indirme yöneticisi, geçmiş |
| CEF motor | ~40 | Güncelleme hattı, çok profil |
| Sandbox | ~35 | Tam seccomp prod profile |
| OSR / GPU | ~45 | Düşük gecikme, tüm platform polish |
| Lertiva entegrasyon | ~60 | Canlı prod tenant |
| Dağıtım | ~50 | **B7 imza**, auto-update imzalı |
| SDL | ~70 | Threat model drift |
| Web uyumluluk | ~55 | WPT ölçeği (fixture ≠ WPT) |
| **Uzantılar** | **~18** | Mağaza, tam MV3; C+.10.1–2 messaging stub ✓ |
| DevTools | ~22 | Tam CDP, panel entegrasyonu |
| Mobil | ~8 | Native iOS/Android tarayıcı |
| Sync / PWA | ~24 | OAuth, çok cihaz; C+.13.1 profil export ✓ |

**Ağırlıklı orta (D):** ~**42%** — en büyük açık: **C10 uzantı**, **C12 mobil**, **C13 sync**, ardından **C9 derinlik** ve **C7 dağıtım**.

```bash
node scripts/verify-competitor-parity-100.mjs    # Ölçek C
node scripts/verify-product-main-pf16.mjs      # Ürün regresyon (main)
node scripts/verify-competitor-deepening-wave-1.mjs  # C+ derinleştirme
```

İlişkili: [COMPETITIVE_ANALYSIS.md](COMPETITIVE_ANALYSIS.md) · [COMPETITOR_DEEPENING.md](COMPETITOR_DEEPENING.md)
