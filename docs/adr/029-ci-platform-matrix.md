# ADR-029: CI çoklu platform smoke

## Durum

Kabul.

## Karar

1. **`rust-matrix.yml`**: `windows-latest`, `macos-latest` — fmt, clippy, test (`explorer-desktop` hariç).
2. **`rust.yml`**: `ubuntu-latest` tam kapı (Tauri deps, deny, audit, desktop check).
3. PR merge: tüm platform smoke’ları yeşil (auto-merge mevcut filtre).

## Sonraki

Windows/macOS Tauri build, imzalama, uzun süreli nightly.
