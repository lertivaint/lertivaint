# Ürün geliştirme — faz faz eksik listesi (verify değil)

**Amaç:** Kullanılabilir masaüstü tarayıcı. Her madde **ürün kodu**; B/C/PF verify tekrarı değil.

**İlerleme:** [PRODUCT_DEVELOPMENT_STATUS.md](PRODUCT_DEVELOPMENT_STATUS.md)

```bash
node scripts/verify-product-development-100.mjs
```

---

## UD0 — Kurallar

- [x] Bu belge tek kaynak; madde kapanınca status + verify güncellenir
- [x] Stretch / Faz 414+ yok ([STRETCH_STATUS.md](STRETCH_STATUS.md)) ✓ wave-9

---

## UD1 — P0: günlük tarayıcı olmadan önce (kritik)

| ID | Madde | Dosya / alan | Durum |
|----|--------|--------------|--------|
| UD1.1 | Release’te `cef-embed` varsayılan (mock yerine) | `lertiva-renderer`, CI | **tamam** ✓ wave-2 |
| UD1.2 | `explorer-renderer` bundle yanında bulunsun | `RendererHostConfig`, `tauri.conf.json` | **tamam** ✓ wave-6 (`resolve_renderer_bin` + stage `bin/`) |
| UD1.3 | CEF yoksa anlamlı hata (synthetic gizlenmesin) | `cef_osr.rs`, `main.js` | **tamam** ✓ wave-2 |
| UD1.4 | OSR canlı kare döngüsü (SPA) | renderer message loop, UI | **tamam** ✓ wave-3 |
| UD1.5 | Sayfaya fare/klavye girdisi | CEF + IPC + canvas | **tamam** ✓ wave-4 |
| UD1.6 | macOS Metal / tam kare CPU yolu UI’da | `osr_macos`, `main.js` | **tamam** ✓ wave-5 |

---

## UD2 — Dβ4 kabuk (masaüstü ürün)

| ID | Madde | Durum |
|----|--------|--------|
| UD2.1 | Geri / ileri Tauri + UI + kısayol | **tamam** ✓ wave-1 |
| UD2.2 | Omnibox URL aktif sekme ile senkron | **tamam** ✓ wave-2 |
| UD2.3 | Sekme değişince omnibox + render yenile | **tamam** ✓ wave-3 |
| UD2.4 | [MACOS_BETA_SITES.md](MACOS_BETA_SITES.md) iframe/CEF smoke | **tamam** ✓ wave-5 |
| UD2.5 | Belge başlığı renderer’dan | shell + bridge | **tamam** ✓ wave-4 |

---

## UD3 — Dβ2–Dβ3 CEF + OSR (macOS)

| ID | Madde | Durum |
|----|--------|--------|
| UD3.1 | macOS varsayılan `.dylib` shim yolu | **tamam** ✓ wave-1 |
| UD3.2 | arm64 CEF + subprocess helper paket | stage script + bundle | **tamam** ✓ wave-5 |
| UD3.3 | R3 Metal external texture (ürün, sadece gate değil) | `lertiva-osr-gpu` | **tamam** ✓ wave-6 |

---

## UD4 — Dβ5–Dβ6 dağıtım

| ID | Madde | Durum |
|----|--------|--------|
| UD4.1 | CEF Framework Tauri bundle’a gömülü | `stage-macos-cef-for-bundle.sh` | **tamam** ✓ wave-6 |
| UD4.2 | Updater gerçek pubkey (placeholder kalkar) | `updater.pubkey` ↔ `tauri.conf.json` | **tamam** ✓ wave-7 |
| UD4.3 | Notarize CI secret’lı yol | `SIGNED_RELEASE.md` | **tamam** ✓ wave-7 |

---

## UD5 — Güvenlik + parity (ürün)

| ID | Madde | Durum |
|----|--------|--------|
| UD5.1 | macOS seatbelt renderer’da | `macos-renderer-seatbelt.sb` | **tamam** ✓ wave-7 |
| UD5.2 | DevTools açınca renderer yeniden başlat | devtools + bridge | **tamam** ✓ wave-8 |

---

## UD6 — v2 (masaüstü kabukta ürün yüzeyi)

Kaynak: [PROGRAM_DESKTOP_V1_SCOPE.md](PROGRAM_DESKTOP_V1_SCOPE.md).

| ID | Madde | Durum |
|----|--------|--------|
| UD6.1 | Kurumsal uzantı paneli (policy-list + sideload onay) | **tamam** ✓ wave-9 |
| UD6.2 | Mobil parite paneli | **tamam** ✓ wave-9 |
| UD6.3 | Sync bulut opt-in + auth stub satırı | **tamam** ✓ wave-9 |

---

## UD7 — Derinleştirme (kapı sonrası kod)

B7 imza/notarize **ürün bitiş** aşamasında; bu faz günlük kullanım delikleri.

| ID | Madde | Durum |
|----|--------|--------|
| UD7.1 | Sekme kalıcılığı Win/mac yolu | **tamam** ✓ wave-10 |
| UD7.2 | Uzantı paneli → runtime host bağlantısı | **tamam** ✓ wave-10 |
| UD7.3 | DevTools ürün UX (port + opt-in) | **tamam** ✓ wave-10 |
| UD7.4 | Sync yerel-first (bulut kapalıyken stub gizle) | **tamam** ✓ wave-10 |
| UD7.5 | Tauri `bundle.active` Linux installer | **tamam** ✓ wave-10 |
| UD7.6 | Ürün CI dalı + A1 verify (`deepening` / A1 branch) | **tamam** ✓ wave-10b |
| UD7.7 | PWA ack → install kilidi + profil `localStorage` | **tamam** ✓ wave-10c |
| UD7.8 | PF16 `main` regresyon (`verify-product-main-pf16`) | **tamam** ✓ wave-10c |

---

## Sıra

```text
UD2.1 → UD3.1 → UD1.2 → UD1.1 → UD1.3 → UD1.4 → UD1.5 → UD2.2–2.5 → UD3.2–3.3 → UD4 → UD5
```

İlişkili: [MACOS_DESKTOP_BETA.md](MACOS_DESKTOP_BETA.md) · [CODE_GAPS_FAZ_PLAN.md](CODE_GAPS_FAZ_PLAN.md)
