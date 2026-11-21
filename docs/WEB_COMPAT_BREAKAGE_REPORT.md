# Web compat kırılma raporu (CPF-6R-2)

Üretim veya golden smoke sırasında site/fixture kırılması için standart akış.

## Issue şablonu

GitHub: **New issue → Web compat regression** (`.github/ISSUE_TEMPLATE/web-compat-regression.yml`)

Zorunlu alanlar: `regression_url`, `fixture_id`, `shell_fix_wave`, beklenen/gerçek, içerik modu, tekrar adımları.

## Operatör

1. `node scripts/verify-e9-web-compat.mjs` — fixture şeması yeşil mi?
2. İlgili URL `testdata/web-compat/fixtures.json` veya `cpf6-golden-live-urls.json` içinde mi?
3. Mac bundled: `bash scripts/mac-explorer-golden-url-smoke.sh "/Applications/Lertivaint Explorer.app"`

## Shell

Explorer ayarları motor satırında CPF-6 `report=1` görünür; bootstrap `data-cpf6-breakage-report-ready`.

**Sözleşme:** `cpf6r2-breakage-v1` — `verify-cpf6r2-breakage-report.mjs`