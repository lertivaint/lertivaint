# ADR-458: E4 sandbox — site-per-process + threat model v2

## Durum

Kabul edildi (Program %100 / E4).

## Karar

- `ProcessSupervisor` + `RendererHost`: site host başına `explorer-renderer` OS süreci.
- Üretim child env: `LERTIVAINT_SANDBOX_ENFORCE=1`, varsayılan `LERTIVAINT_CEF_SUBPROCESS_PATH` (helper mevcutsa).
- `lertiva_core::sandbox::LINUX_CAPABILITY_MATRIX` + `docs/SANDBOX_CAPABILITIES.md`.
- Threat model: `docs/threat-models/v2-desktop-production.md` (v1 WebView içerik riski superseded).

## Doğrulama

`node scripts/verify-e4-sandbox.mjs`
