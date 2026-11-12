# ADR-057: Faz 16 — CEF accelerated dumb fd, VkImportMemoryFdInfoKHR, presign backoff

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_CEF_ACCELERATED_DUMB_FD=1` + dumb prime → `cef_on_accelerated_paint_fd` (OnAcceleratedPaint spike).
2. `LERTIVAINT_VULKAN_IMPORT_MEMORY_FD_KHR=1` → `vk_import_memory_fd_info_khr_spike` GPU stage.
3. `LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF=1` + `REFRESH_MAX` / `BACKOFF_MS` → çoklu 403 retry.

## Sonraki

ADR-058 (Faz 17): CEF real dmabuf fd, Vulkan memory bind, exponential backoff.
