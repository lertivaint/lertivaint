# Performans bütçeleri (Faz 3)

Kaynak sabitler: `crates/lertiva-core/src/perf_budget.rs`

| Metrik | Hedef | Faz 3 |
|--------|-------|-------|
| Sekme sayısı (soft max) | 32 | `ShellState::new_tab` hata |
| Bellek / sekme | 150 MB (uyarı) | Dokümantasyon |
| Chrome UI frame | 16 ms | Dokümantasyon |

CI: `node scripts/check-perf-budget.mjs` — sabitlerin varlığını doğrular.

Regresyon: Faz 3.5’te benchmark + telemetry.
