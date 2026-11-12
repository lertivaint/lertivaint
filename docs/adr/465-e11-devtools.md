# ADR-465: E11 DevTools opt-in

## Durum

Kabul — 2026-11-12

## Karar

1. `lertiva_core::devtools` — port, bind, policy remote, production gate.
2. Renderer child: `REMOTE_DEBUGGING_PORT` + passthrough env.
3. Kullanıcı dokümantasyonu: `docs/DEVTOOLS.md`.
4. `verify-e11-devtools.mjs` lint zincirinde.

## Güvenlik

DevTools kapalı varsayılan; uzak bind yalnızca `LERTIVAINT_DEVTOOLS_POLICY_REMOTE`.

## Doğrulama

```bash
node scripts/verify-e11-devtools.mjs
```
