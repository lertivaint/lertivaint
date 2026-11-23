# CPF-8 SEC — Güvenlik (kapalı varsayılan, localhost) %100

Chrome’dan **daha sıkı** ürün çizgisi: remote debugging varsayılan **kapalı**, açmak için UI onayı, port **localhost** (`127.0.0.1`), LAN bind yalnızca `LERTIVAINT_DEVTOOLS_POLICY_REMOTE=1` ile.

| Faz | Kontrat | Çıktı |
|-----|---------|--------|
| SEC-0 | `cpf8-sec-localhost-default-100-v1` | Rubrik + fixture |
| SEC-1 | B11 ack gate | `set_user_devtools_enabled` |
| SEC-2 | Loopback opt-in | policy yoksa `ENV_BIND=127.0.0.1` zorunlu |
| SEC-3 | Remote policy gate | `bind_allowed` — `0.0.0.0` reddi |

Saha bandı: **~95–100%** (legacy 95, tam 100).

Doğrulama: `node scripts/verify-cpf8-sec0-security-product.mjs` (zincir: `ud0` → `sec0`).