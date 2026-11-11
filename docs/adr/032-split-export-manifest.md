# ADR-032: Split export manifest ve dry-run

## Durum

Kabul — Faz 5 (fiziksel split öncesi).

## Karar

1. **`docs/split-manifest.json`**: `lertivaint-core` (public) ve `lertivaint-integrations` (private) kök listeleri + paylaşılan monorepo dosyaları.
2. **`scripts/verify-split-manifest.mjs`**: `git ls-files` altında her dosya tam olarak bir hedef repoya düşer (shared her iki tarafa da kopyalanır).
3. **`scripts/split-export-plan.mjs`**: `dist/split-export-plan.json` üretir — gelecekte `git archive` / filtre-repo scriptleri için girdi.

## Sonraki

Gerçek ikinci remote, submodule veya `git filter-repo` otomasyonu; private CI staging.

## Referans

- [SPLIT.md](../SPLIT.md)
- [ADR-028](028-repo-split-plan.md)
