# ADR-455: E1 — Rust çekirdek sertleştirme (Program %100)

## Durum

Kabul — Program E1 kapanışı.

## Karar

1. IPC: `MIN_PROTOCOL_VERSION`, `protocol_version_supported`, `migrate_toward_latest` (v1 no-op); geri uyumlu `navigation_committed` JSON decode testi.
2. Policy: `policy_integration` içinde `production_path_strict_site_policy_and_mixed_content` (CSP + mixed content + `PolicyGatedClient`).
3. Fuzz: `scripts/run-fuzz-smoke.sh` + CI `fuzz-smoke` job (`parse_url`, `redirect_chain`).
4. Kalite: [TEST_COVERAGE.md](../TEST_COVERAGE.md) workspace barları.

## Sonraki

Program **E2** — kabuk navigasyon (omnibox → gerçek renderer).
