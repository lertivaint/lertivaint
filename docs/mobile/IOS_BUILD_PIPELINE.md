# iOS build pipeline (B12 gate)

Ürün B12, macOS runner veya **belgelenmiş pipeline** ile iOS derleme kapısını kapatır. Tam `tauri ios build` üretim anahtarları gerektirir; CI’da varsayılan **static gate**.

## Gereksinimler (yerel / macOS CI)

| Araç | Amaç |
|------|------|
| Xcode 15+ | `xcodebuild`, simülatör |
| Rust stable + `cargo tauri` 2.x | iOS hedefi |
| Apple Developer hesabı | Cihaz / TestFlight (üretim) |

## Static gate (varsayılan)

```bash
node scripts/gate-ios-build.mjs
```

Doğrular: bu dosya, `tauri.conf.json` identifier, `lertiva-mobile` iOS platform env.

## Tam derleme (opsiyonel)

```bash
export LERTIVAINT_IOS_BUILD=1
bash scripts/build-ios-gate.sh
```

`LERTIVAINT_MOBILE_MVP_PLATFORM=ios` ile gate testleri çalıştırılabilir.

## Explorer mobil

Kabuk: [apps/explorer-mobile/README.md](../../apps/explorer-mobile/README.md). Parite: [DESKTOP_PARITY.md](DESKTOP_PARITY.md).
