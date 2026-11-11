# ADR-013: Tauri OSR texture stage

## Durum

Kabul — önizleme sahnesi + yapılandırılabilir downscale.

## Karar

1. Renderer: `LERTIVAINT_OSR_PREVIEW_WIDTH/HEIGHT` (max 512) → IPC base64 boyutu.
2. Desktop: `osr-stage` çerçeve boyutuna göre ölçeklenir; canvas önizleme piksellerini `image-rendering: pixelated` ile gösterir.
3. Tam çözünürlük BGRA hâlâ `byte_len` metadata; paylaşımlı bellek ileride.

## Sonraki

Shared memory / texture handle, `cef-embed` subprocess helper binary.
