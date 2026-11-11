# Changelog

Format [Keep a Changelog](https://keepachangelog.com/en/1.1.0/); sürümler [Semantic Versioning](https://semver.org/).

## [Unreleased]

### Added

- Fluent `tr`/`en` chrome locales, `LERTIVAINT_LOCALE`, WCAG skip link + focus chrome (ADR-031).
- Split export manifest + dry-run plan (ADR-032, `split-manifest.json`).
- Win/mac unsigned desktop release jobs + signing doc stub (ADR-033).
- Tauri updater plugin, `updater.json` release asset, opt-in `LERTIVAINT_UPDATER` (ADR-034).
- Opt-in win/mac codesign + updater minisign + SHA256SUMS (ADR-035).
- Fluent strings for renderer status strip and OSR captions (ADR-036).
- macOS notarytool step (opt-in) + Tauri `createUpdaterArtifacts` (ADR-037).
- `git filter-repo` split shell plans from `split-manifest.json` (ADR-038).
- Tauri `bundle.active` + Linux AppImage on tag release (ADR-039).
- Second-remote split push runbook (ADR-040).
- Tag release macOS app/dmg + Windows NSIS bundles (ADR-041).
- Faz 6: `split-dry-run` workflow_dispatch for split plan artifacts (ADR-042).
- Split filter rehearsal tarball + gated remote push workflow (ADR-043/044).
- Production renderer env propagation for CEF embed + OSR (ADR-045).
- DMA-BUF fd zero-copy stand-in + S3-compat object store client (ADR-046/047).
- Faz 5: split planı, çoklu platform CI, bug bounty + release kanalı dokümantasyonu.

### Security

- Entegrasyon HTTP Bearer (ADR-017), production server token zorunluluğu.

## [0.0.1] - 2026-11-11

### Added

- Rust workspace: core, policy, net, bridge, renderer, desktop shell.
- Lertiva Zip / Arc / Page adaptörleri ve HTTP servis stub’ları.
- OSR pipeline: shm, memfd, wgpu texture spike (Linux).

[Unreleased]: https://github.com/lertivaint/lertivaint/compare/v0.0.1...main
[0.0.1]: https://github.com/lertivaint/lertivaint/releases/tag/v0.0.1
