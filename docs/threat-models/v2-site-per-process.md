# Threat model v2 — site-per-process (hedef)

**Kapsam:** Faz 3 çekirdek modeli

## Mitigasyon

- `ProcessSupervisor` host başına renderer slot
- Cross-site `window.opener` yok (CEF aşamasında)

## Durum (E4)

`RendererHost` fiziksel subprocess eşlemesi uygulandı; üretim threat modeli: [v2-desktop-production.md](v2-desktop-production.md).
