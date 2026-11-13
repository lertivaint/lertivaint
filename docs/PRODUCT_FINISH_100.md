# Ürün tamamlama — faz faz %100 (kod)

**Hedef:** Mac/Win saha testi **zorunlu değil**; her boyutta **“(plan)” / stub kalmadan** repo kapıları ve implementasyon sözleşmesi **%100**. Stretch Faz 414+ dahil değil.

**Tek özet komut:**

```bash
node scripts/verify-product-finish-100.mjs
```

Ölçek: yalnızca **kod + CI verify** (ölçek A). İnsan soak / notarized dağıtım ölçek B’dir; PF fazları kodu kapatır.

---

## Faz sırası

| PF | Boyut | %100 kod çıkışı | Verify |
|----|--------|-----------------|--------|
| **PF01** | Program **E1–E13** + **B1–B13** temel kapıları | Tüm `verify-e*` + `verify-b*` | `verify-product-finish-pf01-core.mjs` |
| **PF02** | macOS masaüstü beta (Dβ2–7) | CEF shim, OSR R3, paket, imza sözleşmesi | `verify-macos-desktop-beta-100.mjs` |
| **PF03** | **B3** CEF üç platform | Linux + macOS + Win pin/smoke script | `verify-product-finish-pf03-cef-platforms.mjs` |
| **PF04** | **B5** OSR üç platform | R1/R2 + macOS R3 + Windows R3w gate | `verify-product-finish-pf04-osr-platforms.mjs` |
| **PF05** | **B4.1** seccomp | BPF minimal allowlist spec + env profili | `verify-product-finish-pf05-seccomp-b41.mjs` |
| **PF06** | **B1.1** fuzz | Win/mac matrix’te fuzz-smoke zorunlu | `verify-product-finish-pf06-fuzz-matrix.mjs` |
| **PF07** | **B2** kabuk | B2 + klavye checklist dokümanı bağlı | `verify-product-finish-pf07-shell.mjs` |
| **PF08** | **B6** Lertiva | roundtrip + prod auth gate | `verify-product-finish-pf08-lertiva.mjs` |
| **PF09** | **B7** dağıtım | 3 OS release job + updater dry-run | `verify-product-finish-pf09-distribution.mjs` |
| **PF10** | **B9** web-compat | ≥50 fixture + regresyon doc | `verify-product-finish-pf10-web-compat.mjs` |
| **PF11** | **B10** uzantılar | MVP100 + policy E2E | `verify-product-finish-pf11-extensions.mjs` |
| **PF11b** | **B11** DevTools | prod gate + smoke | `verify-product-finish-pf11b-devtools.mjs` |
| **PF12** | **B12** mobil | ship gate CI | `verify-product-finish-pf12-mobile.mjs` |
| **PF13** | **B13** sync/PWA | sync MVP verify | `verify-product-finish-pf13-sync.mjs` |
| **PF14** | **B8** SDL | audit schedule + checklist | `verify-product-finish-pf14-sdl.mjs` |
| **PF15** | Deploy kapısı | merge-deploy + web-compat main | `verify-product-finish-pf15-deploy.mjs` |
| **PF16** | `main` regresyon | PF01–15 + `verify-product-development-100` | `verify-product-main-pf16.mjs` (`deploy.yml` validate) |

**Kümülatif kod %:** tamamlanan PF sayısı ÷ 15 (PF11b ayrı sayılır → **16 faz**, veya PF11+11b tek satır). **PF16** `main` üzerinde kümülatif doğrulama.

---

## Dal politikası

| Dal | İçerik |
|-----|--------|
| `cursor/product-finish-100-wave1-7ba5` | PF03–PF06 (platform + seccomp + fuzz) |
| Sonraki | PF07–PF15 sırayla veya paralel epic |

---

## İlişkili belgeler

- [CODE_GAPS_FAZ_PLAN.md](CODE_GAPS_FAZ_PLAN.md)
- [MACOS_DESKTOP_BETA.md](MACOS_DESKTOP_BETA.md)
- [PROGRAM_DESKTOP_V1_SCOPE.md](PROGRAM_DESKTOP_V1_SCOPE.md) (v1 Linux odaklı not; **tam ürün %100** bu plandaki PF01–15 ile ölçülür)
