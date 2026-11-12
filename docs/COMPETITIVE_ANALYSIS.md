# Rakip analizi ve %100 olgunluk programı

Bu belge: rakip referansı, **mevcut olgunluk (Kasım 2026)** ve tablodaki her boyutu **%100** yapmak için kapanış kriterleri + epic sırası.

İlgili: [STRATEGY.md](STRATEGY.md) · [ROADMAP.md](ROADMAP.md) (Faz 0–413 spike geçmişi) · [MATURITY_PROGRAM_100.md](MATURITY_PROGRAM_100.md)

---

## Rakipler (özet)

| Ürün | Motor | Güç | Risk / kısıt |
|------|-------|-----|----------------|
| **Firefox** | Gecko + SpiderMonkey | Gizlilik, containers, uzantılar | Legacy API |
| **Chromium** | Blink + V8 | Performans, DevTools, PWA | Kaynak, güncelleme baskısı |
| **Safari / WebKit** | WebKit | Mobil enerji | Platform katıları |
| **Ladybird** | Özgün | Modern kod tabanı | Web uyumluluğu |

**Lertivaint farkı:** Modüler Rust çekirdek + **CEF embed** (kendi motor yok) + **Lertiva Zip/Arc/Page** entegrasyon-first; SDL ve imzalı dağıtım.

---

## Olgunluk matrisi (hedef: her satır %100 yaptık)

Yüzdeler **ürün/kapanış tanımına** göre; rakip sütunu olgun ürün için referans %100.

| Boyut | Rakip ref. | **Şimdi** | **%100 = bitti sayılır** | Epic |
|-------|------------|-----------|---------------------------|------|
| Rust çekirdek (IPC, policy, net, test/CI) | %100 | **100%** ✓ | E1 (ADR-455) | **E1** |
| Kabuk (Tauri, sekme, omnibox, i18n/a11y) | %100 | **100%** ✓ | E2 (ADR-456) | **E2** |
| Gerçek motor (CEF embed, sayfa render) | %100 | **100%** ✓ | E3 (ADR-457) | **E3** |
| Süreç izolasyonu / sandbox | %100 | **100%** ✓ | E4 (ADR-458) | **E4** |
| OSR → GPU → Tauri (üretim) | %100 | **35%** | Gerçek VK/wgpu bind; dma-buf SCM validate; E2E `e2e_wired` prod profile | **E5** |
| Lertiva Zip/Arc/Page | — | **55%** | Üretim sunucu + desktop deep-link E2E; veri kökü ve auth | **E6** |
| Dağıtım (imza, updater, Win/Mac) | %100 | **100%** | İmzalı Linux/Win/Mac artefakt; updater minisign prod; notarization gate | **E7** ✓ |
| Güvenlik SDL | %100 | **70%** | CodeQL + audit ritmi; threat model her major release; bounty triage | **E8** |
| Web uyumluluğu (motor üzerinden) | %100 | **100%** ✓ * | CEF + fixture smoke ≥20, web-compat CI, release blocker | **E3+E9** |
| Uzantılar | Firefox/Chromium %100 | **0%** | WebExtensions alt küme veya kurumsal policy-only eklenti API | **E10** |
| DevTools | Chromium %100 | **100%** ✓ | Remote debugging opt-in, localhost + policy remote | **E11** |
| Mobil tarayıcı | Safari/Chrome %100 | **0%** | Tauri iOS/Android veya ayrı shell; parite hedefi dokümante | **E12** |
| Sync / hesap / PWA | %100 | **100%** ✓ | PWA stub + okuma listesi; local-first, bulut opt-in | **E13** |

\*Kendi JS motoru yok; **%100 web** = CEF üzerinden ölçülür (E9).

### Kalan pay (yapacağız + delik → %100)

| Boyut | Kalan iş (% puan) |
|-------|-------------------|
| Rust çekirdek | 0 |
| Kabuk | 0 |
| Motor | 0 |
| Sandbox | 0 |
| OSR üretim | 65 |
| Lertiva entegrasyon | 45 |
| Dağıtım | 0 |
| SDL | 30 |
| Web (CEF) | 0 |
| Uzantılar | 100 |
| DevTools | 0 |
| Mobil | 100 |
| Sync/PWA | 0 |

**Ağırlıklı MVP (strateji ağırlıkları):** Program **E1–E3** entegre; **E4–E13** merge ile kapanış.

---

## Epic sırası (önerilen — stretch turu dondurulabilir)

Present queue **stretch turları (Faz 414+)** ops/verify spike’ıdır; **%100 programı** için **E1–E13 öncelikli**.

```text
E1 Rust sertleştirme     ██████████████████████████████████████████████████ 100%
E2 Kabuk navigasyon      ██████████████████████████████████████████████████ 100%
E3 CEF embed + texture   ██████████████████████████████████████████████████ 100%
E4 Süreç izolasyonu      ██████████████████████████████████████████████████ 100%
E5 OSR üretim yolu       (E3 ile kısmen paralel) 65%
E6 Lertiva ürünleştirme  45%
E7 Dağıtım               ██████████████████████████████████████████████████ 100%
E8 SDL                   30%
E9 Web uyumluluk smoke   ██████████████████████████████████████████████████ 100%
E10 Uzantılar            100%
E11 DevTools             ██████████████████████████████████████████████████ 100%
E12 Mobil                100%
E13 Sync/PWA             ██████████████████████████████████████████████████ 100%
```

**Kritik yol:** **E3 → E4 → E5 → E2** (sayfa görünür + güvenli + GPU + kabuk).

---

## Sonraki adımlar (belge)

1. ~~Olgunluk matrisi~~ (bu dosya)
2. [MATURITY_PROGRAM_100.md](MATURITY_PROGRAM_100.md) — epic çıkış kriterleri
3. Entegrasyon dalı: `cursor/program-e1-e13-integration-7ba5` — sıralı merge E1→E13
