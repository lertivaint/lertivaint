# SDL ürün %100 (B8)

Program **E8** kapılarına ek olarak ürün ritmi: haftalık otomatik tarama + major release checklist PR’da.

## Haftalık audit ritmi

| Workflow | Cron (UTC) | İçerik |
|----------|------------|--------|
| `codeql.yml` | `30 3 * * 1` | Rust + JavaScript CodeQL |
| `dependency-audit.yml` | `15 4 * * 1` | `cargo audit` + `cargo deny` |

PR ve `main` push’ta aynı job’lar da koşar (integration base dahil).

## Major release — PR checklist

`.github/pull_request_template.md` içinde semver major / güvenlik sınırı PR’ları için [threat-models/MAJOR_RELEASE_REVIEW.md](threat-models/MAJOR_RELEASE_REVIEW.md) maddeleri zorunlu.

Tag öncesi operatör: `LERTIVAINT_THREAT_REVIEW_STAMP=YYYY-MM-DD` — bkz. [SDL_PRODUCTION.md](SDL_PRODUCTION.md).

## Yerel doğrulama

```bash
bash scripts/run-sdl-product-smoke.sh
node scripts/verify-b8-sdl-product.mjs
```

`release.yml` her tag/dispatch’ta threat checklist dosyasının varlığını doğrular.
