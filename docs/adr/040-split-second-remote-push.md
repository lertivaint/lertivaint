# ADR-040: İkinci remote push runbook

## Durum

Kabul — otomasyon yok, runbook + lint.

## Karar

`split-push-remote-plan.mjs` → `dist/split-push-remote.md`; remote URL’ler env ile override.

## Sonraki

GitHub Actions workflow_dispatch split publish (secrets + dry-run).
