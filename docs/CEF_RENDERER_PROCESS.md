# CEF + `explorer-renderer` süreç modeli

## Sıra (stack #21 → #24 → sonrası)

1. Mock/integration HTTP ve OSR IPC altyapısı merge.
2. `cef-embed` + yerel shim build.
3. Tauri OSR stage (ADR-013).

## `cef-embed` renderer süreci

- `explorer-renderer` **browser süreci** olmalı: `lertiva_cef_osr_init` bu PID’de çalışır.
- `cef_execute_process` alt süreç döndürürse ayrı helper binary gerekir (henüz yok); masaüstü şimdilik mock veya dlopen `cef` ile test edilebilir.
- `LD_LIBRARY_PATH` = `third_party/cef/Release`.

## OSR önizleme boyutu

```bash
export LERTIVAINT_OSR_PREVIEW_WIDTH=320
export LERTIVAINT_OSR_PREVIEW_HEIGHT=240
```

Tauri başlığında mantıksal çerçeve boyutu ayrı gösterilir (`frame_width` × `frame_height`).
