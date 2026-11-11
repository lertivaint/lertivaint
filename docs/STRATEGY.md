# Lertivaint Explorer — Kurumsal strateji özeti

Bu belge [strateji raporu](../README.md) ile uyumlu üst düzey kararları sabitler. Ayrıntılı fazlar: [ROADMAP.md](ROADMAP.md).

## Kuzey yıldızı

Modüler, **süreç izole** tarayıcı platformu; **Lertiva Zip / Arc / Page** ile entegrasyon-first; global dağıtım için imzalı sürümler ve SDL.

## Teknoloji (ADR-001)

- **Çekirdek:** Rust (`crates/lertiva-*`)
- **MVP motor:** Chromium/CEF embed (Faz 2 spike)
- **Paralel R&D:** `engine-experiments/` (ileride, ayrı dal veya repo)
- **Tooling CI:** Node `npm run check` + Rust `cargo test/clippy`

## Mimari hedef yapı

```
apps/explorer-desktop/   (Faz 2)
crates/lertiva-{core,policy,net,...}
integrations/lertiva-*
third_party/             (CEF, Faz 2)
```

Faz 5 forge bölünmesi: [SPLIT.md](SPLIT.md), ADR-028.

## Güvenlik

STRIDE tabanlı threat model: [threat-models/v0-browser-process.md](threat-models/v0-browser-process.md)

## Rakip konumlandırma

Uyumluluk için embed motor; farklılaşma Lertiva iş akışları + sıkı varsayılan politika.
