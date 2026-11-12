# ADR-055: Faz 14 — dumb buffer PRIME fd, wgpu external create, STS refresh

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_KMS_DUMB_BUFFER_PRIME=1` → CREATE_DUMB + `PRIME_HANDLE_TO_FD` → `dumb_buffer_prime_fd`.
2. `LERTIVAINT_WGPU_CREATE_EXTERNAL_TEXTURE=1` + dumb prime → `wgpu_create_external_texture_spike` import stage.
3. `LERTIVAINT_STS_CREDENTIAL_REFRESH=1` + `STS_SESSION_TTL_SECS` → in-memory AssumeRole cache / refresh.

## Sonraki

CEF-backed dumb buffer; Vulkan import from dumb prime; presign auto-refresh on 403.
