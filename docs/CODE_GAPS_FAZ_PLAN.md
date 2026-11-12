# Kod eksikleri — faz faz plan (stretch durduruldu)

**Karar (2026-11-12):** Vulkan present queue **stretch Faz 414+** (verify-only turlar, `#478`–`#536`) **donduruldu**. Yeni stretch PR açılmaz; sıradaki iş **`main`’de gerçek ürün kodu** ve entegrasyon merge.

İlgili: [MATURITY_PROGRAM_100.md](MATURITY_PROGRAM_100.md) · [COMPETITIVE_ANALYSIS.md](COMPETITIVE_ANALYSIS.md) · [STRETCH_STATUS.md](STRETCH_STATUS.md)

---

## Neden iki “faz” vardı?

| Hat | Ne yapıyordu? | Kod mu? |
|-----|----------------|---------|
| **Stretch Faz 446–470** | ADR + `verify-fazNNN` + Grafana/branch-drift script assert | Hayır — wiring zaten vardı |
| **Epic E1–E13** | Kabuk, CEF, OSR, uzantı API, mobil gate, sync stub… | **Evet** — `main`’e gidecek asıl diff |

Program matrisi **%100**, epic `verify-e*` kapılarıyla ölçülür. **`main` hâlâ eski yüzdeleri** gösterir çünkü [#477](https://github.com/lertivaint/lertivaint/pull/477) merge edilmedi.

---

## Çalışma sırası (zorunlu)

```text
Kod Faz 0 (merge/CI)  →  Kod Faz 1–13 (`main`’de epic kodu)  →  Kod Faz 14+ (pazar paritesi, isteğe bağlı)
```

Epic kodu **E1→E13** sırası; tek seferde [#477](https://github.com/lertivaint/lertivaint/pull/477) merge de kabul edilebilir (içerik aynı entegrasyon dalı).

---

## Kod Faz 0 — `main`’e taşıma ve CI

**Hedef:** Entegrasyon dalındaki epic kod + verify’ler `main`’de; `npm run check` / GitHub CI yeşil.

| # | Yapılacak | Çıktı |
|---|-----------|--------|
| 0.1 | [#484](https://github.com/lertivaint/lertivaint/pull/484) auto-merge düzeltmesi `main`’e (gerekirse) | Stack merge otomasyonu |
| 0.2 | Epic PR’lar **#464–#476** veya doğrudan **#477** → `main` | ~111 dosya, +4k satır (entegrasyon diff) |
| 0.3 | **#477** CI kırığı: `check`, `rust`, `web-compat` — runner/log kök nedeni | Zorunlu job’lar yeşil |
| 0.4 | `node scripts/verify-maturity-matrix-100.mjs` + `verify-program-e1-e13` `main`’de | Matris dokümanı = repo gerçeği |

**Doğrulama:** `npm run check` (lokal ve CI).

---

## Kod Faz 1 — E1 Rust çekirdek

**`main` öncesi:** ~90% (IPC/policy kısmen, fuzz CI eksik).

| Yapılacak kod / config | Konum (entegrasyonda) | Not |
|------------------------|------------------------|-----|
| IPC envelope sürüm + geri uyum testleri | `lertiva-core`, ADR-455 | Merge ile gelir |
| Policy mixed content + CSP entegrasyon testi | core + test | |
| Fuzz smoke CI | `scripts/run-fuzz-smoke.sh`, workflow | Secrets/ job süresi |
| Clippy deny + coverage dokümantasyonu | `TEST_COVERAGE.md` | |

**Sonrası (Kod Faz 14):** Daha geniş fuzz hedefleri, prod telemetry — program kapısı dışı.

**Doğrulama:** `verify-e1-core-hardening.mjs`

---

## Kod Faz 2 — E2 Kabuk

**`main` öncesi:** ~45% (iframe navigasyon, eksik sekme/a11y).

| Yapılacak | Konum | Not |
|-----------|--------|-----|
| Omnibox → gerçek `RendererHost.navigate` | `explorer-desktop` UI + Tauri | `LERTIVAINT_SHELL_IFRAME_FALLBACK=1` yalnızca fallback |
| Sekme CRUD + opsiyonel kalıcılık | shell UI, ADR-456 | |
| Fluent tam chrome + axe smoke | `run-axe-smoke.mjs` | |

**Sonrası (Kod Faz 14):** Yer imleri senkron UI, indirme yöneticisi, çoklu pencere — ürün backlog.

**Doğrulama:** `verify-e2-shell.mjs`

---

## Kod Faz 3 — E3 Gerçek motor (CEF)

**`main` öncesi:** ~30% (CEF spike, texture üretimde kısmi).

| Yapılacak | Konum | Not |
|-----------|--------|-----|
| `cef-embed` prod: child `explorer-renderer`, OSR onpaint | `lertiva-renderer`, `cef-embed` | |
| Tauri texture / bootstrap prod | `bootstrap_desktop_engine_environment` | |
| Staging profil `osr-e2e` | `profile-by-env.json` | |

**Sonrası (Kod Faz 14):** Günlük sürüş CEF binary pin, macOS/Win CEF paketleme, gerçek site regresyonu (canlı ağ).

**Doğrulama:** `verify-e3-engine.mjs`

---

## Kod Faz 4 — E4 Sandbox

**`main` öncesi:** ~25%.

| Yapılacak | Konum | Not |
|-----------|--------|-----|
| Site-per-process supervisor + CEF subprocess | `RendererHost`, ADR-458 | |
| Threat model v2 | `v2-desktop-production.md` | |
| Capability matrix (Linux) | `SANDBOX_CAPABILITIES.md` | |

**Sonrası (Kod Faz 14):** macOS/Win sandbox parity, seccomp profil sıkılaştırma.

**Doğrulama:** `verify-e4-sandbox.mjs`

---

## Kod Faz 5 — E5 OSR üretim

**`main` öncesi:** ~35%.

| Yapılacak | Konum | Not |
|-----------|--------|-----|
| dma-buf SCM validate + VK/wgpu bind gate | `lertiva-osr-gpu`, Tauri gate | |
| `e2e_wired` prod profile | `osr_production_gate` | CPU fallback dokümante |

**Sonrası (Kod Faz 14):** Donanımda sürekli E2E, latency SLO — stretch **yapılmayacak**.

**Doğrulama:** `verify-e5-osr-production.mjs`

---

## Kod Faz 6 — E6 Lertiva entegrasyon

**`main` öncesi:** ~55%.

| Yapılacak | Konum | Not |
|-----------|--------|-----|
| Production server + auth | integration docs + services | |
| `lertiva://` desktop E2E | shell + hub | |
| Presign prod smoke | `LertivaProductionGate` | |

**Sonrası (Kod Faz 14):** Multi-tenant auth, offline Arc edit.

**Doğrulama:** `verify-e6-lertiva-integration.mjs`

---

## Kod Faz 7 — E7 Dağıtım

**`main` öncesi:** ~55%.

| Yapılacak | Konum | Not |
|-----------|--------|-----|
| İmzalı artefakt pipeline | `release.yml`, `SIGNED_RELEASE.md` | Secrets |
| Updater prod kanalı | `distribution.rs` | |
| macOS notarization gate | `notarize-macos-artifact.sh` | Tag release |

**Sonrası (Kod Faz 14):** Win EV cert, delta updates.

**Doğrulama:** `verify-e7-distribution.mjs`

---

## Kod Faz 8 — E8 SDL

**`main` öncesi:** ~70%.

| Yapılacak | Konum | Not |
|-----------|--------|-----|
| CodeQL + audit ritmi dokümanı | SDL docs, workflows | |
| Release threat model bağlantısı | | |

**Doğrulama:** `verify-e8-sdl.mjs`

---

## Kod Faz 9 — E9 Web uyumluluk

**`main` öncesi:** ~5%.

| Yapılacak | Konum | Not |
|-----------|--------|-----|
| ≥20 fixture + smoke workflow | `testdata/web-compat/`, CI | CEF üzerinden |
| `web_compat_production_gate` | Tauri | |

**Sonrası (Kod Faz 14):** WPT alt küme, top-100 site cron — ayrı bütçe.

**Doğrulama:** `verify-e9-web-compat.mjs`

---

## Kod Faz 10 — E10 Uzantılar

**`main` öncesi:** 0%.

| Yapılacak | Konum | Not |
|-----------|--------|-----|
| Enterprise policy-list + manifest | `extensions/builtin/`, `lertiva-extensions` | **WebExtensions değil** — program tanımı |
| Sideload imza gate | docs + verify | |

**Sonrası (Kod Faz 14):** MV3 alt küme veya store — tabloda “rakip %100” ancak burada kapanır.

**Doğrulama:** `verify-e10-extensions.mjs`

---

## Kod Faz 11 — E11 DevTools

**`main` öncesi:** ~10%.

| Yapılacak | Konum | Not |
|-----------|--------|-----|
| CEF DevTools port / opt-in doküman | ADR + gate | Remote debugging policy |

**Sonrası (Kod Faz 14):** Tam DevTools dock UI.

**Doğrulama:** `verify-e11-devtools.mjs`

---

## Kod Faz 12 — E12 Mobil

**`main` öncesi:** 0%.

| Yapılacak | Konum | Not |
|-----------|--------|-----|
| `explorer-mobile` + `lertiva-mobile` iskelet | apps/crates | Android MVP doküman |
| `mobile_production_gate` desktop’ta | Tauri | Parite checklist |

**Sonrası (Kod Faz 14):** Tauri iOS/Android ship, mağaza.

**Doğrulama:** `verify-e12-mobile.mjs`

---

## Kod Faz 13 — E13 Sync / PWA

**`main` öncesi:** ~5%.

| Yapılacak | Konum | Not |
|-----------|--------|-----|
| Service worker stub + okuma listesi local-first | #476 içeriği | |
| PWA install / offline stub | | |

**Sonrası (Kod Faz 14):** Hesap + çok cihaz sync.

**Doğrulama:** `verify-e13-sync-pwa.mjs`

---

## Kod Faz 14+ — Pazar paritesi (backlog, stretch değil)

Stretch stack **kapatıldı**; aşağıdakiler ayrı ürün epic’leri olarak planlanır (ROADMAP’e yalnızca iş başlayınca Faz numarası verilir):

- Tam WebExtensions / extension store
- Mobil mağaza sürümü
- OSR donanım SLO + gerçek VK prod (ops verify değil, benchmark)
- Sync hesap MVP (E13 ötesi)

---

## PR eşlemesi (merge sırası)

| Kod Faz | Epic | PR (ör.) |
|---------|------|----------|
| 1–13 birlikte | E1–E13 | [#477](https://github.com/lertivaint/lertivaint/pull/477) |
| veya tek tek | E1… | [#464](https://github.com/lertivaint/lertivaint/pull/464) … [#476](https://github.com/lertivaint/lertivaint/pull/476) |

Stretch (durduruldu): [#512](https://github.com/lertivaint/lertivaint/pull/512)–[#536](https://github.com/lertivaint/lertivaint/pull/536) — **merge zorunlu değil**.

---

## Hemen sonraki adım

1. **Kod Faz 0** — `#477` CI’yi düzelt, `main`’e merge.  
2. **`main`’de** `npm run check` + matris verify.  
3. İlk **Kod Faz 14** konusunu ürün önceliğiyle seç (öneri: E3 canlı CEF regresyonu veya E2 kulanıcı testi).
