# OSR → GPU — rakip derinliği %100 (ölçek D, C5)

Chrome/Chromium **Off-Screen Rendering** → GPU → kabuk zinciri: shm LVOS, dma-buf PRIME/SCM, WGPU dış doku, e2e wired smoke, CPU fallback, donanım matrisi.

| Alan | Durum | Kod |
|------|--------|-----|
| SHM / LVOS | ✓ | `osr_shm` |
| DMA-BUF PRIME | ✓ | `osr_dmabuf` |
| WGPU bind | ✓ | `vk_or_wgpu_bind_configured` |
| Üretim kapısı | ✓ | `evaluate_osr_production_gate` |
| Frame bütçesi | ✓ | `OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS` |
| Donanım matrisi | ✓ | `docs/OSR_HARDWARE_MATRIX.md` |
| Derinlik kapısı | ✓ | `c5_osr_depth_competitor_gate` |
| Explorer host | ✓ | `osr_depth_host_status` |

```bash
node scripts/verify-c5-deepening-d100.mjs
```

**Ölçek C** (`verify-c5-osr-competitor.mjs`) dar sözleşme; **D100** bu belge + derinleştirme scripti.
