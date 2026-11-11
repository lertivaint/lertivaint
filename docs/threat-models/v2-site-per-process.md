# Threat model v2 — site-per-process (hedef)

**Kapsam:** Faz 3 çekirdek modeli

## Mitigasyon

- `ProcessSupervisor` host başına renderer slot
- Cross-site `window.opener` yok (CEF aşamasında)

## Açık risk

Masaüstü MVP hâlâ tek WebView — v1 riskleri geçerli ta ki CEF devreye girsin.
