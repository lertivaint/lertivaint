# Performans bütçeleri (Faz 3)

Kaynak sabitler: `crates/lertiva-core/src/perf_budget.rs`

| Metrik | Hedef | Faz 3 |
|--------|-------|-------|
| Sekme sayısı (soft max) | 32 | `ShellState::new_tab` hata |
| Bellek / sekme | 150 MB (uyarı) | Dokümantasyon |
| Chrome UI frame | 16 ms | Dokümantasyon |
| OSR submit → present (60 Hz) | **33 ms** | B5 — `OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS` |

CI: `node scripts/check-perf-budget.mjs` — sabitlerin varlığını doğrular.

## B5 (OSR → GPU)

Üst sınır: `perf_budget::OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS`. Gelecekte histogram/telemetry ile zorlanacak (B5.1).

Regresyon: Faz 3.5’te benchmark + telemetry.
