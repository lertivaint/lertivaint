# ADR-062: Faz 21 — CEF SCM→wgpu E2E bind, unified presign+STS refresh

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_CEF_SCM_WGPU_E2E=1` → shim SCM send + browser validate hops + `cef_scm_wgpu_e2e_status`.
2. Wired export + `WGPU_VALIDATED_PRIME_IMPORT` → `cef_scm_wgpu_e2e_bind_spike` GPU stage.
3. `LERTIVAINT_OBJECT_STORE_UNIFIED_REFRESH=1` → presign 403 clears STS cache and warms AssumeRole session.

## Sonraki

Tauri texture view from E2E bind; production renderer env profile; SigV4 + E2E metrics.
