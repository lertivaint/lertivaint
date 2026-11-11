# ADR-033: Win/mac release artefaktları ve imza yolu

## Durum

Kabul — unsigned CI artefakt + imza sözleşmesi.

## Karar

1. Tag `v*.*.*` push’unda `release.yml` Linux yanında **windows-latest** ve **macos-latest** üzerinde `cargo build --release -p explorer-desktop`.
2. İmzalama adımı şimdilik **no-op**; `docs/SIGNED_RELEASE.md` secret adlarını tanımlar.
3. Tauri `bundle.active: false` — yalnızca binary; installer ve updater ADR sonrası.

## Sonraki

`tauri-bundle` + updater manifest; gerçek signtool / `notarytool` gate’leri.
