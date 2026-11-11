# Threat model v0 — süreç modeli

**Kapsam:** Faz 1–2 browser / network / renderer ayrımı (henüz tam sandbox yok).

## Varlıklar

- Kullanıcı kimlik bilgileri, çerezler, yerel dosyalar
- İndirilen içerik
- Chrome UI (güvenilir)

## STRIDE (özet)

| Tehdit | Örnek | Mitigasyon (hedef) |
|--------|--------|---------------------|
| Spoofing | Sahte origin | TLS, HSTS, URL doğrulama |
| Tampering | MITM | rustls, cert pinning (ileride) |
| Repudiation | — | Audit log (kurumsal, Faz 4+) |
| Info disclosure | Cross-site leak | Site isolation, process per site |
| DoS | Tab crash | Renderer süreç öldürme, UI ayakta |
| Elevation | Renderer → browser | IPC capability, no raw handles |

## Cursor / geliştirme

`src` değişikliği IPC veya ağda → bu tabloyu PR açıklamasında 1 cümleyle referans ver.
