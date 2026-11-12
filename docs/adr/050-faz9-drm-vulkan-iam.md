# ADR-050: Faz 9 — drm prime fd, Vulkan import spike, presign IAM

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_OSR_DMABUF_REAL_FD=1` → `DmaBufMemfdExport.drm_prime_fd` + `drm_modifier` linear, `import_status=drm_prime_real_fd_validated`.
2. `LERTIVAINT_VULKAN_DMABUF_IMPORT=1` + Vulkan adapter → `GpuTextureStage` `VK_EXT_external_memory_dma_buf`, handle `DMA_BUF_FD`.
3. `LERTIVAINT_OBJECT_STORE_PRESIGN_IAM=1` + `PRESIGN_ALLOW_PREFIX` + optional `LERTIVAINT_S3_SESSION_TOKEN` (SigV4).

## Sonraki

Kernel drm ioctl dma-buf export; bound wgpu external texture; STS + narrow IAM roles in deploy.
