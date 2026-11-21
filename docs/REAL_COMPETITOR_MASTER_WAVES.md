# Gerçek rakip seviyesi — master dalgalar (R1–R10)

**Amaç:** Chrome / Firefox / Arc *kullanıcı hissi* %100. Repo’daki `verify-c*` yeşili ≠ ürün parity; bu plan **ekranda görülen** işi tanımlar.

**Referans UI:** Günlük sürücü yeni sekme (arama + kısayollar + araçlar), içerik alanı dolu, entegrasyonlar yan/çekmece.

---

## Durum özeti

| Dalga | Kullanıcı çıktısı | Bağımlılık | Repo durumu |
|-------|-------------------|------------|-------------|
| **R1** | Entegrasyonlar varsayılan kapalı; viewport öncelikli; motor uyarı banner | — | **Bu dalga (0.0.9)** |
| **R2** | Yeni sekme: arama, kısayollar, saat/pomodoro/görev widget’ları | R1 | **Bu dalga (0.0.9)** |
| **R3** | macOS gerçek CEF bundle → gerçek URL render | Big Sur build + `third_party/cef` | **Hazır:** `mac-r3-cef-pipeline.sh` (Mac’te çalıştır) |
| **R4** | OSR/GPU üretim yolu; karmaşık SPA smoke | R3 | Linux/Mac CI |
| **R5** | Günlük sürücü polish: indirme rafı, sekme grupları, omnibox öneri | R3 | Kod |
| **R6** | Uzantı runtime host (sideload sonrası çalışan MV3 minimal) | R3 | Kod |
| **R7** | DevTools kullanıcı açılışı + güvenli port | R3 | Kod |
| **R8** | Sync/PWA MVP (1 hesap, 1 PWA install akışı) | R3 | Kod + servis |
| **R9** | İmzalı dmg/notarize + Tauri updater → `lertivault.xyz` | Apple creds | Mac CI |
| **R10** | Vitrin = ürün screenshot; SEO; sürüm notları canlı | R1–R9 | Deploy |

**Tek seferde bitirilemeyen:** R3–R4 (fiziksel CEF), R9 (imza). Agent tek PR’da **R1–R2** teslim eder; Mac’te **R3** sonrası kalan dalgalar hızlanır.

---

## Kapanış kriterleri (gerçek rakip)

1. Yeni sekme açılışı: referans ekran görüntüsüne yakın dolu dashboard (arama + araçlar).
2. `https://` herhangi bir site içerik alanında render (CEF).
3. Entegrasyon panelleri içeriği yemez.
4. Vitrin dmg sürümü = kabuk sürümü = manifest.
5. `node scripts/verify-real-competitor-ux.mjs` yeşil (R1–R2 + R5 kabuk + CPF-PROGRAM-R-7 master checklist).
6. `node scripts/verify-live-vitrin-releases.mjs --quick` Mac satırı güncel.

---

## Sizin sıra (Mac)

```bash
./scripts/mac-sync-main-for-vitrin.sh
./scripts/publish-vitrin-macos-unsigned.sh   # 0.0.9+
```

R3 için: [MAC_R3_CEF_INTEL.md](MAC_R3_CEF_INTEL.md) → `./scripts/mac-r3-cef-pipeline.sh`