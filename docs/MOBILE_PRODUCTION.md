# Mobil üretim (E12)

## Strateji (ADR-466)

- **Tauri mobile** bu repo içinde geliştirilir (ayrı repo yok).
- **İlk MVP platform:** Android navigasyon + OSR stub.
- iOS aynı `lertiva-mobile` API’si ile genişletilir.

## Operatör

```bash
export LERTIVAINT_MOBILE_STRICT=1
export LERTIVAINT_MOBILE_MVP_PLATFORM=android
```

## Doğrulama

```bash
node scripts/verify-e12-mobile.mjs
node scripts/verify-cpf12-mobile.mjs
node scripts/verify-b12-mobile-ship-gate.mjs
```

Bkz. [mobile/DESKTOP_PARITY.md](mobile/DESKTOP_PARITY.md), [MOBILE_PRODUCT_B12.md](MOBILE_PRODUCT_B12.md).
