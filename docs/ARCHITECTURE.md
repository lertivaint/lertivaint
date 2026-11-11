# Mimari (güncel)

Strateji: [STRATEGY.md](STRATEGY.md) · ADR-001: Rust çekirdek + embed motor.

```
┌─────────────────────────────────────────────────────────┐
│  apps/explorer-desktop   (Tauri + ui/ chrome)          │
│  crates/lertiva-shell    (tabs, omnibox state)         │
├─────────────────────────────────────────────────────────┤
│  crates/lertiva-policy   │  site isolation, CSP stub   │
├─────────────────────────────────────────────────────────┤
│  crates/lertiva-net      │  HttpClient, DnsResolver    │
├─────────────────────────────────────────────────────────┤
│  crates/lertiva-core     │  IPC, ProcessRole, errors    │
└─────────────────────────────────────────────────────────┘
         ▲                          ▲
         │                          │
  integrations/lertiva-*     lertiva:// handlers (Faz 4)
  lertiva-bridge             IntegrationHub + renderer host
  third_party/               CEF slot (FFI sonra)
```

## İlkeler

1. **Süreç ayrımı** — Browser / Network / GPU / Renderer (`ProcessRole`).
2. **Tek yön** — `apps` → `policy` → `net` → `core`.
3. **Legacy** — `packages/*` yeni koda kapalı; taşınanlar `archive/`.

## Threat model

[threat-models/v0-browser-process.md](threat-models/v0-browser-process.md)
