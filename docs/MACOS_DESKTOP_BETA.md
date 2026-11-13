# macOS masaüstü beta (Dβ) — faz planı

Kapsam: **yalnızca** `explorer-desktop` kapalı beta; öncelik **macOS arm64**. Mobil/sync/uzantı mağazası bu planda yok.

**Kod %100 kapısı (Mac denemesi yok):**

```bash
node scripts/verify-macos-desktop-beta-100.mjs
```

İlerleme: [CODE_GAPS_FAZ_PLAN.md](CODE_GAPS_FAZ_PLAN.md) · **Ürün maddeleri:** [PRODUCT_DEVELOPMENT_WAVE.md](PRODUCT_DEVELOPMENT_WAVE.md) · CEF: [CEF_BINARY_MATRIX.md](CEF_BINARY_MATRIX.md)

## Faz durumu (kod)

| Faz | Ad | Kapı |
|-----|-----|------|
| Dβ0 | CI | `main` yeşil |
| Dβ1 | Geliştirici zinciri | [CEF_BUILD.md](CEF_BUILD.md) macOS |
| Dβ2 | CEF arm64 + shim | `verify-macos-desktop-beta-dbeta2.mjs` |
| Dβ3 | OSR R3 Metal gate | `verify-macos-desktop-beta-dbeta3.mjs` |
| Dβ4 | Kabuk + beta URL | `verify-macos-desktop-beta-dbeta4.mjs` |
| Dβ5 | CEF stage + Tauri bundle | `verify-macos-desktop-beta-dbeta5.mjs` |
| Dβ6 | İmza / notarize CI | `verify-macos-desktop-beta-dbeta6.mjs` · [SIGNED_RELEASE.md](SIGNED_RELEASE.md) |
| Dβ7 | Soak şablonu | `verify-macos-desktop-beta-dbeta7.mjs` |

## Betikler

| Aşama | Komut |
|--------|--------|
| CEF mock + native (Mac+CEF) | `bash scripts/run-cef-macos-native-smoke.sh` |
| OSR macOS beta | `bash scripts/run-osr-macos-beta-smoke.sh` |
| CEF bundle stage | `bash scripts/stage-macos-cef-for-bundle.sh` |
| Tauri dmg/app | `TAURI_BUNDLES=app,dmg ./scripts/build-tauri-bundle.sh` |

## Dβ4 — Beta site listesi

[MACOS_BETA_SITES.md](MACOS_BETA_SITES.md)

## Dβ7 — Soak

[MACOS_BETA_SOAK.md](MACOS_BETA_SOAK.md)
