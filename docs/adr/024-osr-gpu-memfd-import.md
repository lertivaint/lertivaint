# ADR-024: OSR GPU upload from PRIME memfd

## Durum

Kabul — Linux mmap spike.

## Karar

1. `bgra_from_memfd_export` mmap’ler sealed memfd LVOS’u (shm path tekrar okunmaz).
2. `LERTIVAINT_OSR_GPU_MEMFD=1` + `LERTIVAINT_OSR_GPU=1` → Tauri `stage_osr_gpu_from_memfd`.
3. wgpu durumu: `wgpu_texture_uploaded_from_memfd`.
4. Gerçek DRM PRIME zero-copy import hâlâ sonraki faz.

## Sonraki

Vulkan `VK_EXT_external_memory_dma_buf` ile doğrudan texture bind.
