# ADR-045: Production renderer environment propagation

## Durum

Kabul — Faz 6.

## Karar

`LERTIVAINT_PRODUCTION_RENDERER=1` → `RendererHost` spawn’ında CEF/OSR env + paint backend seçimi (`renderer_env.rs`).

## Sonraki

Release `explorer-renderer` `cef-embed` feature ile paketleme; gerçek texture handle (FD) CEF `OnAcceleratedPaint`.
