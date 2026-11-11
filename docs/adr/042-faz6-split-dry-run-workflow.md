# ADR-042: Split dry-run GitHub workflow

## Durum

Kabul — Faz 6 ilk adım.

## Karar

`workflow_dispatch` **split-dry-run.yml** üretim split öncesi plan artefaktlarını yükler; `git filter-repo` çalıştırmaz.

## Sonraki

Secret-gated push workflow; core repo CI.
