# ADR-022: OSR DRM PRIME — memfd staging

## Durum

Kabul — Linux dev spike.

## Karar

1. `lertiva_core::osr_dmabuf::export_from_shm_path` LVOS shm okur, **sealed memfd** üretir (`MFD_ALLOW_SEALING`, `F_SEAL_WRITE`).
2. `DmaBufMemfdExport`: width/height, fourcc `AR24`, stride, memfd, `import_status=memfd_prime_ready`.
3. Tauri `stage_osr_dmabuf` — `LERTIVAINT_OSR_DMABUF=1` iken UI tam çözünürlük sonrası çağırır.
4. Gerçek **DRM ioctl / wgpu texture** import sonraki adım; bugün yalnızca fd hazırlığı.

## Sonraki

`dma_buf` sync, Tauri 2 texture plugin veya raw Vulkan interop.
