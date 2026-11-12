# Merge + deploy kontrol kapısı

## Merge sırası (A0 → ürün)

```text
#537 plan → #477 E1–E13 entegrasyon → main
       ↓
cursor/b1-rust-product (#538) → entegrasyon veya main (tek hat)
```

Stretch PR’lar (#512+) merge hattına **dahil değil**.

## CI (PR’lar)

| Workflow | Tetik | Amaç |
|----------|--------|------|
| `check.yml` | PR → `main` veya `cursor/program-e1-e13-integration-7ba5` | `npm run check` |
| `rust.yml` | aynı | format, clippy, test, fuzz, coverage |
| `web-compat.yml` | aynı | E9 fixtures |
| `auto-merge-cursor.yml` | `cursor/*` PR | sıra + yeşil check sonrası squash merge |

**auto-merge** kendi kendini required check saymaz; stack beklerken **başarısız sayılmaz**.

## Deploy (`main` push)

| Aşama | Workflow | Not |
|-------|----------|-----|
| Doğrulama | `deploy.yml` → `validate` | `verify-merge-deploy-gate.mjs` + `npm run check` |
| Artefakt | `deploy.yml` → `deploy` matrix | staging + production |

Manuel: `workflow_dispatch` + `release.yml` tag / dispatch.

## Yerel kontrol

```bash
node scripts/verify-merge-deploy-gate.mjs
npm run check
```
