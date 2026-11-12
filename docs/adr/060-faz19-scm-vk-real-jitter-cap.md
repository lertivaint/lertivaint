# ADR-060: Faz 19 — SCM dma-buf validate, real VK bind, presign jitter cap

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_CEF_SCM_DMABUF_VALIDATE=1` + prime SCM path → `validate_drm_prime_fd` on recv + `cef_scm_dmabuf_validate_status`.
2. `LERTIVAINT_VULKAN_REAL_MEMORY_BIND=1` + `VULKAN_BIND_IMAGE_MEMORY2` → `vulkan_real_memory_bind_spike` GPU stage.
3. `LERTIVAINT_OBJECT_STORE_PRESIGN_JITTER_RANDOM=1` + `BACKOFF_MAX_MS` → pseudo-random jitter and capped exponential backoff.

## Sonraki

Live CEF accelerated paint fd loop; wgpu import from validated prime; STS refresh coalescing.
