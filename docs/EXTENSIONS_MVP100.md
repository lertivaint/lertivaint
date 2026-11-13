# Uzantılar — ürün %100 MVP (B10)

Program **E10** gate: manifest, crate, `EXTENSIONS_PRODUCTION` policy.  
**B10 hedefi:** Chrome Web Store derinliği değil; **MV3 alt küme** ile ürün delik = 0.

## Hedef API alt kümesi (v1 B10)

| API | Kullanım | Gate |
|-----|----------|------|
| `runtime` | mesajlaşma, yükleme olayı | örnek uzantı |
| `storage` | `local` okuma/yazma | round-trip test |
| `tabs` | aktif sekme sorgu (salt okunur) | policy allowlist |

## E2E (plan)

1. Policy-list’e örnek uzantı ekle  
2. Yükle → `storage` set → renderer mesajı al  
3. Bozuk imza → reddedilir (negatif test)

**Kapanış:** `verify-b10-extensions-mvp.mjs` (eklenecek) + E10 verify.
