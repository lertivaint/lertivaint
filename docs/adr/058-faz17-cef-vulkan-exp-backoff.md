# ADR-058: Faz 17 — CEF real dmabuf, Vulkan memory bind, exponential backoff

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_CEF_REAL_DMABUF_FD=1` → `cef_real_dmabuf_fd` from accelerated paint chain + shim fd validate.
2. `LERTIVAINT_VULKAN_MEMORY_BIND=1` → `vulkan_memory_bind_spike` GPU stage (KHR öncesi bind metadata).
3. `LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_EXPONENTIAL=1` → `BACKOFF_MS * 2^retry_index` (cap 6).

## Sonraki

SCM_RIGHTS CEF fd; `vkBindImageMemory2`; jitter + cap on presign backoff.
