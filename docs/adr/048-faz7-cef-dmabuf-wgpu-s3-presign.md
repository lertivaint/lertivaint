# ADR-048: Faz 7 — CEF accelerated fd, wgpu external, S3 presign

## Durum

Kabul — spike / stand-in.

## Karar

1. `LERTIVAINT_CEF_ACCELERATED_FD=1` → renderer `osr_cef_accelerated_stub`, pixel format `bgra8_cef_accelerated_paint_stub`, PRIME export `cef_accelerated_fd` (dup memfd).
2. `lertiva_osr_gpu::upload_from_drm_prime_fd` — fd `fcntl` doğrulama, `wgpu_vulkan_external_memory_dma_buf` CPU köprüsü; gerçek `ExternalImage` sonraki.
3. `LERTIVAINT_OBJECT_STORE_PRESIGN=1` + `LERTIVAINT_OBJECT_STORE_PRESIGN_TEMPLATE` (`{key}`) → `object_store_get` presigned URL.

## Sonraki

CEF shim `OnAcceleratedPaint` gerçek fd + SCM_RIGHTS; Vulkan `VK_EXT_external_memory_dma_buf` import; AWS SigV4 presign üretimi.
