# ADR-049: Faz 8 — CEF accelerated shim, SCM prime fd, Vulkan probe, SigV4

## Durum

Kabul — spike.

## Karar

1. CEF shim `lertiva_cef_osr_navigate2` + `LERTIVAINT_CEF_ACCELERATED_SHIM=1` → memfd BGRA accelerated callback; Rust dup fd → IPC `osr_accelerated_fd`.
2. `LERTIVAINT_OSR_FD_PRIME_SCM=1` + `LERTIVAINT_OSR_FD_RAW_BGRA=1` → SCM_RIGHTS raw BGRA memfd from shim fd.
3. `lertiva_osr_gpu::probe_vulkan_dma_buf_ext` → `GpuTextureStage.vulkan_ext_dma_buf` (Vulkan backend probe).
4. `LERTIVAINT_OBJECT_STORE_SIGV4=1` + AWS env → SigV4 presigned GET (`object_store_sigv4`).

## Sonraki

Gerçek CEF `OnAcceleratedPaint` dma-buf; `VK_EXT_external_memory_dma_buf` texture import; IAM policy + rotation for presign credentials.
