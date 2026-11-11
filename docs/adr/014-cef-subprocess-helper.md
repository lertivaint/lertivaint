# ADR-014: CEF subprocess helper binary

## Durum

Kabul — Linux `cef-embed` spike.

## Karar

1. `cef_subprocess_helper` — `cef_execute_process` only (`native/cef_osr_shim/cef_subprocess_main.cpp`).
2. Browser (`explorer-renderer` with `cef-embed`): `lertiva_cef_osr_try_execute_subprocess` at startup; `init2` sets `browser_subprocess_path`.
3. Env: `LERTIVAINT_CEF_SUBPROCESS_PATH` (default `target/cef-shim/build/cef_subprocess_helper`).

## Sonuçlar

- Explorer-renderer PID browser kalmalı; GPU/renderer çocukları helper üzerinden.
- macOS/Windows helper adları sonraki faz.
