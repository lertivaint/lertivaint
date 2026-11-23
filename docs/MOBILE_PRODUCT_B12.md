# Mobil ürün %100 (B12)

## Kapanış kriterleri

| Madde | Ürün kapısı |
|-------|----------------|
| Android debug APK | `build-android-debug-apk.sh` + static gate (CI); isteğe bağlı `LERTIVAINT_ANDROID_BUILD=1` |
| iOS | `IOS_BUILD_PIPELINE.md` + `gate-ios-build.mjs` |
| Parite %80+ `done` | `lertiva_mobile::parity_meets_ship_gate()` |

## Doğrulama

```bash
bash scripts/run-mobile-product-smoke.sh
node scripts/verify-b12-mobile-ship-gate.mjs
node scripts/verify-cpf12-intel-field-signoff.mjs
node scripts/verify-cpf12-intel-field-chain.mjs
```

Mac operatör: `bash scripts/mac-explorer-cpf12-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"` (`cpf12-intel-field-chain-v1`).

E12 tabanı: `node scripts/verify-e12-mobile.mjs`.

## CI

- `check.yml` → **mobile product (B12)**
- `.github/workflows/mobile-ship-gate.yml` → Android static + iOS doc gate
