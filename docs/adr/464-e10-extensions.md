# ADR-464: E10 uzantılar — enterprise API, sideload

## Durum

Kabul — 2026-11-12

## Karar

1. **WebExtensions tam alt küme yok** — **enterprise-v1** API (policy, Lertiva köprüsü genişlemeleri).
2. İlk paket: `lertivaint.policy-list` (host allow/block listesi).
3. Dağıtım: **sideload only**; `store: false` manifest; imza = rules SHA-256.
4. Crate: `lertiva-extensions`; Tauri `extensions_production_gate` + `policy_list_extension_entries`.

## Reddedilen

Public extension marketplace (store) v1 kapsamında.

## Doğrulama

```bash
node scripts/verify-e10-extensions.mjs
```
