# OSR üretim yolu (E5)

**Profil:** `LERTIVAINT_PRODUCTION_RENDERER_PROFILE=osr-e2e` (bkz. `docs/CEF_PRODUCTION.md`).

## SCM DMA-BUF doğrulama

- Env: `LERTIVAINT_CEF_SCM_DMABUF_VALIDATE=1` + `LERTIVAINT_CEF_FD_PRIME_SCM=1`
- Metadata: `DmaBufMemfdExport.cef_scm_dmabuf_validate_status`
- Kod: `lertiva_core::osr_dmabuf::cef_scm_dmabuf_validate_active()`

## E2E wired (GPU + Tauri)

- Env: `LERTIVAINT_CEF_SCM_WGPU_E2E=1`, `LERTIVAINT_OSR_GPU=1`, `LERTIVAINT_OSR_GPU_MEMFD=1`
- Wired koşulu: `cef_scm_wgpu_e2e_status` içinde `e2e_wired`
- Masaüstü: `stage_osr_gpu_e2e_texture_view` → `OsrE2eMetricsSnapshot`
- Metrikler: `LERTIVAINT_OSR_E2E_METRICS=1`, Prometheus `lertivaint_osr_e2e_wired_spike_total`

## VK / wgpu bind

- En az biri: `LERTIVAINT_WGPU_CREATE_EXTERNAL_TEXTURE`, `LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE`, `LERTIVAINT_VULKAN_PRESENT_QUEUE`
- Gate: `lertiva_core::osr_production::evaluate_osr_production_gate()`

## CPU fallback (testli)

GPU veya memfd başarısız olduğunda:

1. Renderer `LERTIVAINT_OSR_SHM=1` ile tam çözünürlük yazar veya önizleme base64 gönderir.
2. Masaüstü `read_osr_shm` + `blitBgraToCanvas` (`apps/explorer-desktop/ui/main.js`).
3. Sıfır kopya yok: `import_status` `prime_fd_zero_copy_*` iken CPU mmap yolu kullanılır (`osr_dmabuf::zero_copy_enabled` testleri).

## Doğrulama

```bash
node scripts/verify-e5-osr-production.mjs
```

Tauri: `invoke("osr_production_gate")` — üretim bayraklarının anlık görüntüsü.
