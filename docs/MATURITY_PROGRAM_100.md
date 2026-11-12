# Program %100 — epic kapanış kriterleri

[COMPETITIVE_ANALYSIS.md](COMPETITIVE_ANALYSIS.md) matrisindeki her satırı **%100 yaptık** durumuna getirmek için ölçülebilir çıkışlar. ROADMAP’teki mevcut **Faz 414+ stretch** hattı bu programa **alternatif/paralel**.

**Masaüstü v1 kapsamı:** [PROGRAM_DESKTOP_V1_SCOPE.md](PROGRAM_DESKTOP_V1_SCOPE.md) — **E10** ve **E12** **v2** (v1 %100 hesabına dahil değil). v1 için **E1–E9, E11, E13** (ve E6–E8 ürün hattı).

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

- [x] Zip/Arc/Page: production server + auth (`LERTIVA_INTEGRATION_PRODUCTION.md`)
- [x] `lertiva://` E2E desktop’tan aç/kaydet (hub + shell navigate_lertiva; bootstrap test)
- [x] Uzak object store presign prod smoke (`LertivaProductionGate`)

## E6 tamamlandı

**Doğrulama:** `node scripts/verify-e6-lertiva-integration.mjs`

Sonraki: **E7** — dağıtım.

---

## E7 — Dağıtım (55% → 100%)

- [ ] ROADMAP **Kalan:** kod imzalama secrets, Win/macOS matris CI yeşil
- [ ] Updater prod kanalı; RELEASE_CHANNEL uyumu
- [ ] Notarization gate (macOS) tag release’te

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

## E10 — Uzantılar — **v2** (masaüstü v1 dışı)

v1 non-goal. v2’de:

- [ ] ADR: WebExtensions alt küme **veya** kurumsal-only API
- [ ] İlk eklenti: policy/policy-liste veya Lertiva köprüsü
- [ ] Mağaza yok; sideload + imza

---

## E11 — DevTools (10% → 100%)

- [ ] CEF remote debugging / DevTools UI opt-in
- [ ] Güvenlik: yalnızca localhost veya policy flag
- [ ] Kullanıcı dokümantasyonu

---

## E12 — Mobil — **v2** (masaüstü v1 dışı; mobil sonra sırayla)

v1 non-goal. v2’de:

- [ ] Strateji ADR: Tauri mobile vs ayrı repo
- [ ] MVP: tek platform (iOS veya Android) navigasyon + OSR stub
- [ ] Parite tablosu masaüstü ile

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
| **Rakip yüzey (v1)** | E9, E11, E13 | Kalan satırlar **→ %100** (E10/E12 v2 hariç) |
| **Stretch faz 414+** | — | Program metriğine **ihmal edilebilir** katkı |

ROADMAP güncellemesi: **Faz 500** serisi = E1, **Faz 501** = E2, … (veya epic başına tek büyük faz) — uygulama başlarken ADR ile numaralandırılır.

Sonraki uygulama adımı: **E7 (dağıtım)**. v2: **E10 / E12** mobil ve uzantı turları.
