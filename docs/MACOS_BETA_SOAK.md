# macOS kapalı beta — soak şablonu (Dβ7)

**Süre:** 14 gün · **Kitle:** 3–5 internal tester · **Build:** notarized veya documented unsigned.

## P0 (bloklayıcı)

- [ ] Uygulama açılmıyor / anında çöküyor
- [ ] Veri kaybı (sekme kalıcılığı dosyası bozulması)
- [ ] Açık sandbox bypass (üretim seatbelt dışı)

## P1 (kayıt, release sonrası)

- [ ] Tek site render bozuk (liste: MACOS_BETA_SITES.md)
- [ ] GPU yolu düşük performans (fallback kabul)

## Günlük kayıt

| Gün | Build | URL denemeleri | Not |
|-----|-------|----------------|-----|
| 1 | | | |

## Kapanış

- P0 = 0 → `v0.1.0-beta` etiketi önerilir.
- Açık P1 → CHANGELOG “Known issues”.
