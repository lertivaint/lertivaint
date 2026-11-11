# ADR-026: OSR DMA-BUF zero-copy (capability)

## Durum

Kabul — capability flag + CPU fallback.

## Karar

1. `LERTIVAINT_OSR_DMABUF_ZERO_COPY=1` — istenen yol; gerçek dma-buf fd (CEF `OnAcceleratedPaint`) henüz yok.
2. `GpuTextureStage.zero_copy` + `import_path` UI’da raporlanır.
3. Memfd spike: `dma_buf_zero_copy_unavailable_cpu_fallback` → mevcut mmap + `write_texture`.
4. Sonraki: Vulkan `VK_EXT_external_memory_dma_buf` ile fd import.

## Sonraki

Memfd fd stand-in (ADR-046); CEF accelerated paint fd → wgpu external texture.
