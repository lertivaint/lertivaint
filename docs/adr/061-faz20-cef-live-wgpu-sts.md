# ADR-061: Faz 20 — CEF accel live loop, wgpu validated prime, STS coalesce

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_CEF_ACCELERATED_PAINT_LIVE=1` → OnAcceleratedPaint fd tick + `cef_accelerated_paint_live_status`.
2. `LERTIVAINT_WGPU_VALIDATED_PRIME_IMPORT=1` + SCM validate ok → `wgpu_validated_prime_import_spike`.
3. `LERTIVAINT_STS_REFRESH_COALESCE=1` → mutex-serialized AssumeRole refresh under TTL cache.

## Sonraki

End-to-end CEF shim fd → browser SCM → wgpu texture bind; presign + STS unified refresh policy.
