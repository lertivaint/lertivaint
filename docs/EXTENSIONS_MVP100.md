# Uzantılar — ürün %100 MVP (B10)

Program **E10** gate: manifest, crate, `EXTENSIONS_PRODUCTION` policy.  
**B10 hedefi:** Chrome Web Store derinliği değil; **MV3 alt küme** ile ürün delik = 0.

## Hedef API alt kümesi (v1 B10)

| API | Kullanım | Gate |
|-----|----------|------|
| `runtime` | mesajlaşma, yükleme olayı | örnek uzantı |
| `storage` | `local` okuma/yazma | round-trip test |
| `tabs` | aktif sekme sorgu (salt okunur) | policy allowlist |

## E2E (ürün ✓)

1. `extensions/builtin/policy-list` + `extensions/builtin/mvp-smoke`  
2. `cargo test -p lertiva-extensions b10_` — yükleme, `storage`, `runtime`, `tabs`  
3. Bozuk imza → `SignatureError::DigestMismatch`

**Kapanış:** `verify-b10-extensions-mvp.mjs` + E10 verify.
