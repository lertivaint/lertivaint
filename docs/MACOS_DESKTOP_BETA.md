# macOS masaüstü beta (Dβ) — faz planı

Kapsam: **yalnızca** `explorer-desktop` kapalı beta; öncelik **macOS arm64**. Mobil/sync/uzantı mağazası bu planda yok.

İlerleme özeti: [CODE_GAPS_FAZ_PLAN.md](CODE_GAPS_FAZ_PLAN.md) · CEF: [CEF_BINARY_MATRIX.md](CEF_BINARY_MATRIX.md)

## Faz durumu

| Faz | Ad | Repo durumu |
|-----|-----|-------------|
| Dβ0 | CI kapıları | ✓ `main` |
| Dβ1 | Geliştirici zinciri | [CEF_BUILD.md](CEF_BUILD.md) macOS bölümü |
| Dβ2 | CEF arm64 pin + shim | **aktif** — matris + `run-cef-macos-native-smoke.sh` |
| Dβ3 | OSR → Tauri (Metal) | sırada |
| Dβ4 | Kabuk günlük sürüş | [MACOS_BETA_SITES.md](MACOS_BETA_SITES.md) |
| Dβ5 | `.app` / dmg iç beta | `build-tauri-bundle.sh` |
| Dβ6 | İmza + notarization | [SIGNED_RELEASE.md](SIGNED_RELEASE.md) |
| Dβ7 | Soak (2 hafta) | — |

## Dβ1 — Hızlı başlangıç (Apple Silicon)

```bash
# Araçlar: Xcode CLT, Rust stable, Node 20+, cmake
cargo build -p explorer-desktop --release
bash scripts/run-cef-macos-native-smoke.sh
```

## Dβ2 — CEF kurulum

1. [CEF builds](https://cef-builds.spotifycdn.com/index.html) → **macOS ARM64** Standard, pin tablodaki sürüm.
2. `third_party/cef/` altına aç.
3. `bash scripts/run-cef-macos-native-smoke.sh`

## Dβ4 — Beta site listesi

Manuel kabuk testi: [MACOS_BETA_SITES.md](MACOS_BETA_SITES.md).
