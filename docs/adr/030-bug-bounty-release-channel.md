# ADR-030: Bug bounty + güncelleme kanalı

## Durum

Kabul — Faz 5 dokümantasyon + CI release notu.

## Karar

1. **`docs/BUG_BOUNTY.md`** — kapsam, bildirim, süreç (`SECURITY.md` ile uyumlu).
2. **`docs/RELEASE_CHANNEL.md`** — semver tag, `release.yml`, güvenlik patch kanalı.
3. **`CHANGELOG.md`** — Keep a Changelog; release notları kaynağı.
4. **`scripts/render-release-notes.mjs`** — tag için CHANGELOG + son commit özeti.
5. **`release.yml`** — `publish` job: GitHub Release, `generate_release_notes` + CHANGELOG ek.

## Sonraki

Ücretli bounty platform, Tauri auto-updater, imzalı Windows/macOS.
