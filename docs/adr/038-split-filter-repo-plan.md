# ADR-038: git-filter-repo taşıma planı

## Durum

Kabul — üretim çalıştırma manuel.

## Karar

`split-filter-repo-plan.mjs` → `dist/split-*-filter-repo.sh`. Varsayılan dry-run; `SPLIT_FILTER_EXECUTE=1` ile `git filter-repo --path …`.

## Sonraki

İkinci remote push, private CI, submodule pin.
