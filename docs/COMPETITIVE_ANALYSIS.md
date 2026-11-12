# Rakip analizi ve %100 olgunluk programı

Bu belge: rakip referansı, **mevcut olgunluk (Kasım 2026)** ve tablodaki her boyutu **%100** yapmak için kapanış kriterleri + epic sırası.

İlgili: [STRATEGY.md](STRATEGY.md) · [ROADMAP.md](ROADMAP.md) (Faz 0–413 spike geçmişi) · [MATURITY_PROGRAM_100.md](MATURITY_PROGRAM_100.md) · [PROGRAM_DESKTOP_V1_SCOPE.md](PROGRAM_DESKTOP_V1_SCOPE.md)

**Masaüstü v1 %100:** **E10** (uzantı) ve **E12** (mobil) **v2 deferred** — aşağıdaki matris kalan payına **0** katkı.

---

## Rakipler (özet)

| Ürün | Motor | Güç | Risk / kısıt |
|------|-------|-----|----------------|
| **Firefox** | Gecko + SpiderMonkey | Gizlilik, containers, uzantılar | Legacy API |
| **Chromium** | Blink + V8 | Performans, DevTools, PWA | Kaynak, güncelleme baskısı |
| **Safari / WebKit** | WebKit | Mobil enerji | Platform katmanları |
| **Ladybird** | Özgün | Modern kod tabanı | Web uyumluluği |

**Lertivaint farkı:** Modüler Rust çekirdek + **CEF embed** (kendi motor yok) + **Lertiva Zip/Arc/Page** entegrasyon-first; SDL ve imzalı dağıtım.

---

## Olgunluk matrisi (hedef: her satır %100 yaptık)

Yüzdeler **ürün/kapanış tanımına** göre; rakip sütunu olgun ürün için referans %100.

| Boyut | Rakip ref. | **Şimdi** | **%100 = bitti sayılır** | Epic |
|-------|------------|-----------|---------------------------|------|
| Rust çekirdek (IPC, policy, net, test/CI) | %100 | **90%** | Workspace fuzz/policy entegrasyon prod; IPC sürümleme; `npm run check` + matris yeşil | **E1** |
| Kabuk (Tauri, sekme, omnibox, i18n/a11y) | %100 | **45%** | HTTPS gerçek navigasyon; sekmeler ↔ renderer; WCAG smoke; Fluent tam chrome | **E2** |
| Gerçek motor (CEF embed, sayfa render) | %100 | **30%** | Tam CEF embed; BGRA/OSR frame üretimi; texture Tauri’de canlı | **E3** |
| Süreç izolasyonu / sandbox | %100 | **25%** | Site-per-process CEF; threat model v2 yeşil; sandbox dokümanı = uygulama | **E4** |
| OSR → GPU → Tauri (üretim) | %100 | **35%** | Gerçek VK/wgpu bind; dma-buf SCM validate; E2E `e2e_wired` prod profile | **E5** |
| Lertiva Zip/Arc/Page | — | **100%** | Üretim sunucu + desktop deep-link E2E; veri kökü ve auth | **E6** ✓ |
| Dağıtım (imza, updater, Win/Mac) | %100 | **55%** | İmzalı Linux/Win/Mac artefakt; updater minisign prod; notarization gate | **E7** |
| Güvenlik SDL | %100 | **70%** | CodeQL + audit ritmi; threat model her major release; bounty triage | **E8** |
| Web uyumluluğu (motor üzerinden) | %100 | **5%** * | CEF ship + smoke suite (top sites / web-platform alt küme) | **E3+E9** |
| Uzantılar | Firefox/Chromium %100 | **v2** | WebExtensions alt küme veya kurumsal policy-only eklenti API | **E10** (v2) |
| DevTools | Chromium %100 | **10%** | CEF DevTools port / remote debugging dokümanlı + opt-in | **E11** |
| Mobil tarayıcı | Safari/Chrome %100 | **v2** | Tauri iOS/Android veya ayrı shell; parite hedefi dokümante | **E12** (v2) |
| Sync / hesap / PWA | %100 | **5%** | Hesap opsiyonel; PWA install + offline stub; sync MVP (yer imi) | **E13** |

\*Kendi JS motoru yok; **%100 web** = CEF üzerinden ölçülür (E9).

### Kalan pay (yapacağız + delik → %100)

Her satır için: `kalan % = 100 − şimdi`, epic tamamlanınca **şimdi → 100**.

| Boyut | Kalan iş (% puan) |
|-------|-------------------|
| Rust çekirdek | 10 |
| Kabuk | 55 |
| Motor | 70 |
| Sandbox | 75 |
| OSR üretim | 65 |
| Lertiva entegrasyon | 0 |
| Dağıtım | 45 |
| SDL | 30 |
| Web (CEF) | 95 |
| Uzantılar (v2) | 0 |
| DevTools | 90 |
| Mobil (v2) | 0 |
| Sync/PWA | 95 |

**Ağırlıklı masaüstü v1:** E10/E12 hariç E1–E9, E11, E13 ile **%100** kapanış hedefi; v2’de mobil + uzantı ayrı tur.

---

## Epic sırası (önerilen — stretch turu dondurulabilir)

Present queue **stretch turları (Faz 414+)** ops/verify spike’ıdır; **%100 programı** için **E1–E13 öncelikli**. İki hat paralel veya stretch dondurulur.

```text
E1 Rust sertleştirme     ██████████ 10%
E2 Kabuk navigasyon      ████████████████████████████████ 55%
E3 CEF embed + texture   ██████████████████████████████████████████████████ 70%
E4 Süreç izolasyonu      (E3 sonrası) 75%
E5 OSR üretim yolu       (E3 ile kısmen paralel) 65%
E6 Lertiva ürünleştirme  45%
E7 Dağıtım               45%
E8 SDL                   30%
E9 Web uyumluluk smoke   95% (E3 gerekir)
E10 Uzantılar            v2 (v1 dışı)
E11 DevTools             90%
E12 Mobil                v2 (v1 dışı)
E13 Sync/PWA             95%
```

**Kritik yol:** **E3 → E4 → E5 → E2** (sayfa görünür + güvenli + GPU + kabuk).

---

## Sonraki adımlar (belge)

1. ~~Olgunluk matrisi~~ (bu dosya)
2. [MATURITY_PROGRAM_100.md](MATURITY_PROGRAM_100.md) — epic çıkış kriterleri ve ROADMAP bağlantısı
3. Motor başına süreç diyagramı (CEF vs Firefox vs Chromium) — E3 kickoff
4. ~~Non-goal revizyonu~~ — E10/E12 **v2** (`PROGRAM_DESKTOP_V1_SCOPE.md`)
5. Lisans uyumluluğu matrisi (MIT + CEF/üçüncü parti)
