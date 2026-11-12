# Program %100 — epic kapanış kriterleri

[COMPETITIVE_ANALYSIS.md](COMPETITIVE_ANALYSIS.md) matrisindeki her satırı **%100 yaptık** durumuna getirmek için ölçülebilir çıkışlar. ROADMAP’teki mevcut **Faz 414+ stretch** hattı bu programa **alternatif/paralel**; ürün %100 için **E1–E13 zorunlu**.

---

## E1 — Rust çekirdek (90% → 100%)

- [ ] IPC envelope sürüm migrasyonu + geri uyumluluk testi
- [ ] Policy: mixed content + CSP en az bir entegrasyon testi üretim yolunda
- [ ] `cargo fuzz` / redirect zinciri CI’da zorunlu yeşil
- [ ] Clippy deny + workspace test coverage hedefi dokümante

**Doğrulama:** `npm run check` + `cargo test --workspace` + policy integration.

---

## E2 — Kabuk (45% → 100%)

- [ ] Omnibox → `RendererHost.navigate` gerçek URL (mock değil, CEF bağlı)
- [ ] Sekme modeli: oluştur/kapat/yenile; durum kalıcılığı (opsiyonel dosya)
- [ ] Fluent: omnibox, sekme, hata sayfaları tam
- [ ] WCAG: klavye omnibox, focus ring, axe smoke (CI)

---

## E3 — Gerçek motor (30% → 100%)

- [ ] ROADMAP **Kalan:** tam CEF embed + texture Tauri kapalı
- [ ] `cef-embed` prod path: explorer-renderer child + onpaint OSR
- [ ] Tauri texture binding canlı (ADR-063/065 zinciri üretimde)
- [ ] Üretim renderer profile (`osr-e2e`) varsayılan staging’de

---

## E4 — Sandbox (25% → 100%)

- [ ] Site-per-process supervisor + CEF subprocess gerçek
- [ ] Threat model v1 → v2: WebView riski kaldırılmış
- [ ] Sandbox capability matrix (Linux first)

**Bağımlılık:** E3.

---

## E5 — OSR üretim (35% → 100%)

- [ ] ROADMAP **Kalan:** dma-buf SCM validate + gerçek VK bind
- [ ] `e2e_wired` prod gate: Tauri stage + metrics
- [ ] Fallback CPU path dokümante ve testli

**Bağımlılık:** E3 (paralel mühendislik mümkün).

---

## E6 — Lertiva entegrasyon (55% → 100%)

- [ ] Zip/Arc/Page: production server + auth
- [ ] `lertiva://` E2E desktop’tan aç/kaydet
- [ ] Uzak object store presign prod smoke

---

## E7 — Dağıtım (55% → 100%)

- [x] ROADMAP **Kalan:** kod imzalama secrets, Win/macOS matris CI yeşil (`release.yml` + `SIGNED_RELEASE.md`)
- [x] Updater prod kanalı; RELEASE_CHANNEL uyumu (`distribution.rs`, ADR-461)
- [x] Notarization gate (macOS) tag release’te (`notarize-macos-artifact.sh`)

## E7 tamamlandı

**Doğrulama:** `node scripts/verify-e7-distribution.mjs`

Sonraki: **E8** — SDL.

---

## E8 — SDL (70% → 100%)

- [ ] CodeQL + `cargo audit` kırılmazlık politikası
- [ ] Major release öncesi threat model review checklist
- [ ] BUG_BOUNTY triage SLA dokümante

---

## E9 — Web uyumluluk (5% → 100%, CEF üzerinden)

- [ ] Smoke: N≥20 internal URL / public fixture listesi
- [ ] Web-platform veya WPT alt küme CI (opsiyonel ağır job)
- [ ] Kırılma = release blocker tanımı

**Bağımlılık:** E3.

---

## E10 — Uzantılar (0% → 100%)

- [ ] ADR: WebExtensions alt küme **veya** kurumsal-only API
- [ ] İlk eklenti: policy/policy-liste veya Lertiva köprüsü
- [ ] Mağaza yok; sideload + imza

**Bağımlılık:** E3, E4.

---

## E11 — DevTools (10% → 100%)

- [ ] CEF remote debugging / DevTools UI opt-in
- [ ] Güvenlik: yalnızca localhost veya policy flag
- [ ] Kullanıcı dokümantasyonu

---

## E12 — Mobil (0% → 100%)

- [ ] Strateji ADR: Tauri mobile vs ayrı repo
- [ ] MVP: tek platform (iOS veya Android) navigasyon + OSR stub
- [ ] Parite tablosu masaüstü ile

**Not:** E12 istenmiyorsa COMPETITIVE_ANALYSIS’ta “v2” olarak işaretlenir; matris %100 **masaüstü kapsamı** ile sınırlanır.

---

## E13 — Sync / PWA (5% → 100%)

- [ ] PWA: install prompt + service worker stub (CEF/Chromium yetenekleri)
- [ ] Sync MVP: yer imleri veya okuma listesi (hesap opsiyonel)
- [ ] Gizlilik: varsayılan yerel-only

---

## İlerleme özeti (program metriği)

| Aşama | Epic’ler | Matris etkisi (yaklaşık) |
|-------|----------|---------------------------|
| **Çekirdek ürün** | E1–E8 | MVP ağırlıklı **~48% → ~92%** |
| **Rakip yüzey** | E9–E13 | Kalan satırlar **→ %100** |
| **Stretch faz 414+** | — | Program metriğine **ihmal edilebilir** katkı |

ROADMAP güncellemesi: **Faz 500** serisi = E1, **Faz 501** = E2, … (veya epic başına tek büyük faz) — uygulama başlarken ADR ile numaralandırılır.

Sonraki uygulama adımı önerisi: **E3 (CEF + texture)** — en yüksek kritik yol; stretch Faz 414 dondurulabilir.
