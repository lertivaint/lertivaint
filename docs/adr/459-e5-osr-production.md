# ADR-459: E5 OSR üretim — SCM validate, e2e_wired gate, CPU fallback

## Durum

Kabul edildi (Program %100 / E5).

## Karar

- `lertiva_core::osr_production::evaluate_osr_production_gate()` üretim bayraklarını tek struct’ta toplar.
- SCM DMA-BUF: mevcut `cef_scm_dmabuf_validate_*` zinciri zorunlu üretim parçası.
- `e2e_wired`: `stage_osr_gpu_e2e_texture_view` + `OSR_E2E_METRICS` prod gözlemi.
- CPU fallback: SHM/fd + canvas blit dokümante (`docs/OSR_PRODUCTION.md`) ve unit testlerle kilitli.

## Doğrulama

`node scripts/verify-e5-osr-production.mjs`
