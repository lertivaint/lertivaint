# Explorer Mobile (E12 MVP / B12 ürün)

**Strateji:** Tauri mobile hedefi bu monorepo içinde; ilk MVP **Android** (`LERTIVAINT_MOBILE_MVP_PLATFORM=android`).

- Navigasyon + OSR stub: `lertiva-mobile`
- **B12 Android:** `android-debug-apk-gate.json` + `scripts/build-android-debug-apk.sh` (CI static gate)
- **B12 iOS:** [IOS_BUILD_PIPELINE.md](../../docs/mobile/IOS_BUILD_PIPELINE.md)

## Yerel

```bash
cargo test -p lertiva-mobile
bash scripts/run-mobile-product-smoke.sh
node scripts/verify-b12-mobile-ship-gate.mjs
```

Parite: [docs/mobile/DESKTOP_PARITY.md](../../docs/mobile/DESKTOP_PARITY.md).
