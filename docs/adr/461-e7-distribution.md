# ADR-461: E7 dağıtım — imza matrisi, updater kanalı, notarize gate

## Durum

Kabul edildi (Program %100 / E7).

## Karar

- Release workflow: Linux + Windows + macOS artefakt; tag’te macOS notarize + updater manifest minisign.
- Runtime prod gate: `DistributionProductionGate` (`RELEASE_CHANNEL` + updater endpoint).
- CI: `verify-e7-distribution.mjs` (mevcut signed-release + updater verify dahil).

## Doğrulama

`node scripts/verify-e7-distribution.mjs`
