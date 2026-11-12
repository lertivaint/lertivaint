# Explorer Mobile (E12 MVP)

**Strateji:** Tauri mobile hedefi bu monorepo içinde; ilk MVP **Android** (`LERTIVAINT_MOBILE_MVP_PLATFORM=android`).

Bu dizin şimdilik kabuk öncesi yer tutucu. Navigasyon + OSR stub mantığı `lertiva-mobile` crate’inde test edilir; tam `tauri android init` ürün paketi sonraki sprint.

## Yerel

```bash
cargo test -p lertiva-mobile
node scripts/verify-e12-mobile.mjs
```

Parite: [docs/mobile/DESKTOP_PARITY.md](../../docs/mobile/DESKTOP_PARITY.md).
