# ADR-035: Release signing pipeline (opt-in secrets)

## Durum

Kabul — secret yoksa davranış değişmez.

## Karar

1. **Windows:** `sign-windows-artifact.ps1` + `signtool` when `WINDOWS_CERTIFICATE_*` secrets set.
2. **macOS:** `sign-macos-artifact.sh` + `codesign` when `APPLE_*` secrets set.
3. **Publish:** `hash-release-artifacts.mjs` → `dist/SHA256SUMS`; `finalize-updater-manifest.mjs` minisign when `UPDATER_SIGNING_PRIVATE_KEY` set.
4. Notarization (`notarytool`) ayrı adım — dokümante, uygulanmadı.

## Sonraki

Apple notarization gate, Authenticode timestamp zorunluluğu, Tauri `createUpdaterArtifacts: true`.
