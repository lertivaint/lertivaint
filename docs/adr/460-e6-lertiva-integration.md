# ADR-460: E6 Lertiva entegrasyon + masaüstü v1 kapsamı (E10/E12 v2)

## Durum

Kabul edildi.

## Karar

- E6 kapanış: Zip/Arc/Page hub, integration HTTP Bearer, presign prod gate, `lertiva_production_gate`.
- **Masaüstü v1 %100** E10 (uzantı) ve E12 (mobil) **hariç** — `docs/PROGRAM_DESKTOP_V1_SCOPE.md`.
- v2 epic’leri program sırasında mobil/uzantı turunda yeniden açılır.

## Doğrulama

`node scripts/verify-e6-lertiva-integration.mjs`
