# ADR-466: E12 mobil — Tauri monorepo, Android MVP

## Durum

Kabul — 2026-11-12

## Karar

1. **Ayrı repo yok** — Tauri mobile ileride `apps/explorer-mobile` kabuğunda.
2. **MVP:** Android, `navigate_stub` + `osr_stub_surface` (`lertiva-mobile`).
3. Parite tablosu: `docs/mobile/DESKTOP_PARITY.md`.
4. Masaüstü Tauri komutları: `mobile_production_gate`, `mobile_parity_table`.

## Reddedilen

İlk sürümde tam CEF/OSR GPU paritesi mobilde.

## Doğrulama

```bash
node scripts/verify-e12-mobile.mjs
```
