# ADR-056: Faz 15 — CEF dumb handoff, Vulkan dumb prime, presign 403 refresh

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_CEF_DUMB_BUFFER_HANDOFF=1` + dumb prime → `cef_dumb_buffer_handoff_status` + optional CEF fd dup.
2. `LERTIVAINT_VULKAN_DUMB_PRIME_IMPORT=1` → `vulkan_dumb_prime_import_spike` GPU stage.
3. `LERTIVAINT_OBJECT_STORE_PRESIGN_403_REFRESH=1` → STS cache clear + one presign/SigV4 retry on HTTP 403.

## Sonraki

CEF OnAcceleratedPaint real dumb fd; `VkImportMemoryFdInfoKHR` bind; multi-retry presign backoff.
