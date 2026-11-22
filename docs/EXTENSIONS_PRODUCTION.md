# Uzantılar üretim (E10)

**WebExtension mağazası yok.** Kurumsal **enterprise-v1** API: sideload + manifest imzası (SHA-256 rules digest).

## İlk eklenti: policy-list

| Alan | Değer |
|------|--------|
| Kimlik | `lertivaint.policy-list` |
| Yetenek | `policy.list` |
| Dosyalar | `extensions/builtin/policy-list/` |

Host kuralları `rules.json`; manifest `rules_sha256_hex` ile bütünlük doğrulanır.

## Sideload

Operatör dizini (ileride): `LERTIVAINT_EXTENSION_DIR`. V1’de gömülü **policy-list** zorunlu; ek paketler aynı manifest şemasını kullanır.

Günlük dmg (CPF-7 EX-2): Ayarlar → Motor → **Uzantılar üretim kapısı** (`production_extensions_enabled`, varsayılan açık) — `sync_production_extensions_process_env` ile `LERTIVAINT_PRODUCTION_EXTENSIONS`, `LERTIVAINT_EXTENSIONS_STRICT` ve sideload ack bu süreçte senkronlanır.

```bash
export LERTIVAINT_EXTENSIONS_STRICT=1
export LERTIVAINT_EXTENSION_SIDELOAD_ACK=1
```

Gate: `lertiva_extensions::evaluate_extensions_production_gate()`.

## Doğrulama

```bash
node scripts/verify-e10-extensions.mjs
```
