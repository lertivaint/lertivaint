# Threat model v2 — masaüstü üretim (CEF + site-per-process)

**Durum:** E4 kapanış — v1 WebView **içerik** riski üretim yolunda kaldırıldı.

**Kapsam:** `explorer-desktop` + `explorer-renderer` + CEF subprocess (Linux first).

## v1’den farklar

| Risk (v1) | v2 mitigasyon |
|-----------|----------------|
| Sayfa içeriği Tauri WebView’da tek süreç | Sayfa pikseli **yalnızca OSR**; `RendererHost` site başına `explorer-renderer` child |
| Site izolasyonu yok | `ProcessSupervisor` + host başına subprocess |
| CEF yok | `cef-embed` + `cef_subprocess_helper` üretim env (`LERTIVAINT_PRODUCTION_RENDERER`) |

## Kalan riskler

- CEF/Chromium güvenlik yamaları — tedarik zinciri (`third_party/cef`, SDL E8).
- GPU süreçleri — capability matrix `cef_subprocess` sütunu; seccomp sonraki sürüm.
- Mock paint backend (shim yok): yalnızca geliştirme; üretimde shim zorunlu (`docs/CEF_BUILD.md`).

## B4 üretim checklist

- [x] `LINUX_CAPABILITY_MATRIX` ↔ `SANDBOX_CAPABILITIES.md` (`verify-b4-sandbox-linux-parity.mjs`)
- [x] Win/macOS stub yol haritası (`SANDBOX_PLATFORM_ROADMAP.md`)
- [x] Linux seccomp BPF allowlist spec (PF05 — `BPF_RENDERER_MINIMAL_SYSCALLS`, kernel attach B4.1.1)

## Doğrulama

```bash
node scripts/verify-e4-sandbox.mjs
node scripts/verify-b4-sandbox-linux-parity.mjs
```

**Önceki modeller:** [v1-mvp-desktop.md](v1-mvp-desktop.md) (superseded for production content), [v2-site-per-process.md](v2-site-per-process.md), [v2_5-renderer-subprocess.md](v2_5-renderer-subprocess.md).
