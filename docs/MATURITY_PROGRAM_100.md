# Program %100 — epic kapanış kriterleri

[COMPETITIVE_ANALYSIS.md](COMPETITIVE_ANALYSIS.md) matrisindeki her satırı **%100 yaptık** durumuna getirmek için ölçülebilir çıkışlar. **Stretch Faz 414+ durduruldu**; sıradaki iş **`main` kodu:** [CODE_GAPS_FAZ_PLAN.md](CODE_GAPS_FAZ_PLAN.md).

**Entegrasyon:** `cursor/program-e1-e13-integration-7ba5` — epic PR’ları E1→E13 sıralı merge.

---

## E1 — Rust çekirdek (90% → 100%)

- [x] IPC envelope sürüm migrasyonu + geri uyumluluk testi (ADR-455)
- [x] Policy: mixed content + CSP en az bir entegrasyon testi üretim yolunda (ADR-455)
- [x] `cargo fuzz` / redirect zinciri CI’da zorunlu yeşil (`fuzz-smoke` job)
- [x] Clippy deny + workspace test coverage hedefi dokümante (`TEST_COVERAGE.md`)

## E1 tamamlandı

**Doğrulama:** `npm run check` + `verify-e1-core-hardening.mjs` + `scripts/run-fuzz-smoke.sh` (CI).

Sonraki: **E2** — kabuk.

---

## E2 — Kabuk (45% → 100%)

- [x] Omnibox → `RendererHost.navigate` gerçek URL (iframe yalnızca `LERTIVAINT_SHELL_IFRAME_FALLBACK=1`)
- [x] Sekme modeli: oluştur/kapat/yenile; durum kalıcılığı (opsiyonel dosya, ADR-456)
- [x] Fluent: omnibox, sekme, hata sayfaları tam
- [x] WCAG: klavye omnibox, focus ring, axe smoke (CI — `run-axe-smoke.mjs`)

## E2 tamamlandı

**Doğrulama:** `node scripts/verify-e2-shell.mjs`

Sonraki: **E3** — gerçek motor.

---

## E3 — Gerçek motor (30% → 100%)

- [x] ROADMAP **Kalan:** tam CEF embed + texture Tauri kapalı (prod env + desktop bootstrap, ADR-457)
- [x] `cef-embed` prod path: explorer-renderer child + onpaint OSR
- [x] Tauri texture binding canlı (ADR-063/065 zinciri üretimde — `bootstrap_desktop_engine_environment`)
- [x] Üretim renderer profile (`osr-e2e`) varsayılan staging’de

## E3 tamamlandı

**Doğrulama:** `node scripts/verify-e3-engine.mjs`

Sonraki: **E4** — sandbox.

---

## E4 — Sandbox (25% → 100%)

- [x] Site-per-process supervisor + CEF subprocess gerçek (`RendererHost`, ADR-458)
- [x] Threat model v1 → v2: WebView riski kaldırılmış (`v2-desktop-production.md`)
- [x] Sandbox capability matrix (Linux first — `SANDBOX_CAPABILITIES.md`)

## E4 tamamlandı

**Doğrulama:** `node scripts/verify-e4-sandbox.mjs`

Sonraki: **E5** — OSR üretim yolu.

---

## E5 — OSR üretim (35% → 100%)

- [x] ROADMAP **Kalan:** dma-buf SCM validate + gerçek VK bind (gate + ADR-459)
- [x] `e2e_wired` prod gate: Tauri `osr_production_gate` + `stage_osr_gpu_e2e_texture_view` + metrics
- [x] Fallback CPU path dokümante ve testli (`docs/OSR_PRODUCTION.md`)

## E5 tamamlandı

**Doğrulama:** `node scripts/verify-e5-osr-production.mjs`

Sonraki: **E6** — Lertiva entegrasyon.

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

- [x] ROADMAP **Kalan:** kod imzalama secrets, Win/macOS matris CI yeşil (`release.yml` + `SIGNED_RELEASE.md`)
- [x] Updater prod kanalı; RELEASE_CHANNEL uyumu (`distribution.rs`, ADR-461)
- [x] Notarization gate (macOS) tag release’te (`notarize-macos-artifact.sh`)

## E7 tamamlandı

**Doğrulama:** `node scripts/verify-e7-distribution.mjs`

Sonraki: **E8** — SDL.

---

## E8 tamamlandı

**Doğrulama:** `node scripts/verify-e8-sdl.mjs`

Sonraki: **E9** — web uyumluluk.

---

## E9 tamamlandı

**Doğrulama:** `node scripts/verify-e9-web-compat.mjs`

Sonraki: **E10** — uzantılar, ardından **E11** DevTools.

---

## E10 tamamlandı

**Doğrulama:** `node scripts/verify-e10-extensions.mjs`

Sonraki: **E11** — DevTools.

---

## E11 tamamlandı

**Doğrulama:** `node scripts/verify-e11-devtools.mjs`

Sonraki: **E12** — mobil.

---

## E12 tamamlandı

**Doğrulama:** `node scripts/verify-e12-mobile.mjs`

Sonraki: **E13** — Sync / PWA.

---

## E13 tamamlandı — Program E1–E13 kapandı

**Doğrulama:** `node scripts/verify-e13-sync-pwa.mjs`

Epic serisi **E1–E13** için çıkış artefaktları PR’larda; merge sonrası `npm run check` / epic verify zinciri tam ürün %100 matrisini hedefler.

---

## İlerleme özeti (program metriği)

| Aşama | Epic’ler | Matris etkisi (yaklaşık) |
|-------|----------|---------------------------|
| **Çekirdek ürün** | E1–E8 | MVP ağırlıklı **~48% → ~92%** |
| **Rakip yüzey** | E9–E13 | **→ %100** (entegrasyon dalında) |
| **Stretch faz 414+** | — | Program metriğine **ihmal edilebilir** katkı |

ROADMAP güncellemesi: **Faz 500** serisi = E1, **Faz 501** = E2, … (veya epic başına tek büyük faz) — uygulama başlarken ADR ile numaralandırılır.

**Matris kapısı:** `node scripts/verify-maturity-matrix-100.mjs` — `COMPETITIVE_ANALYSIS.md` içinde 13 satır **100%** / delik **0%** assert.

Sonraki: [CODE_GAPS_FAZ_PLAN.md](CODE_GAPS_FAZ_PLAN.md) **Kod Faz 0** (entegrasyon → `main`).
