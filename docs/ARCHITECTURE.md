# Mimari Taslak

```
┌─────────────────────────────────────────────────────────┐
│  packages/shell          (UI: sekmeler, chrome)          │
├─────────────────────────────────────────────────────────┤
│  packages/renderer       (layout/paint pipeline iface)  │
├─────────────────────────────────────────────────────────┤
│  packages/network        (HTTP, DNS, cache, cookies)    │
├─────────────────────────────────────────────────────────┤
│  packages/core           (IPC, processes, config)       │
└─────────────────────────────────────────────────────────┘
         ▲                          ▲
         │                          │
  integrations/lertiva-*     (gelecek adaptörler)
```

## İlkeler

1. **Süreç ayrımı**: UI ≠ içerik ≠ ağ (mümkün olan en erken noktada).
2. **Arayüz önce**: `renderer` ve `network` başlangıçta trait/interface + mock.
3. **Tek yönlü bağımlılık**: `shell` → `renderer` → `network` → `core` (ters yok).

## Teknoloji (henüz bağlanmadı)

Dil ve framework Faz 1 başında karar verilecek (adaylar: Rust çekirdek + platform UI, veya Electron geçici kabuk). Karar `docs/adr/` altında ADR olarak yazılacak.
