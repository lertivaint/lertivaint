# GitHub ayarları (tek seferlik)

**Otomatik:** `apply-github-setup` workflow’u bu adımların çoğunu API ile uygular (`main` push veya **Actions → apply-github-setup → Run workflow**).

Cursor Cloud token’ı admin değilse workflow `GITHUB_TOKEN` ile kısmen yetkilidir; tam yetki için repo secret: **`REPO_ADMIN_PAT`** (fine-grained PAT: *Administration* read/write, *Contents*, *Pull requests*, *Actions*).

Elle yapılacak kalan (gerekirse):

- **Allow auto-merge** hâlâ kapalıysa: Settings → General → **Allow auto-merge**
- **Branch protection** (ücretsiz *private* repo): GitHub Pro veya repo public — yoksa `check` + `auto-merge-cursor` yeterli
- Canlı deploy: `DEPLOY_WEBHOOK_URL` secret (varsa)

## Repo → General

- **Allow auto-merge**: ✅
- **Automatically delete head branches**: ✅
- **Default squash merge** (isteğe bağlı, önerilir): Squash merge seçili

## Repo → Environments

- Ortam adı: `production` (deploy workflow kullanır)
- İsteğe bağlı: required reviewers kapalı (tam otomasyon için)

## Repo → Secrets and variables → Actions

| Secret | Ne zaman |
|--------|----------|
| `DEPLOY_WEBHOOK_URL` | Canlı hosting’e otomatik bildirim için |

## Repo → Branches → Branch protection (`main`)

Önerilen (auto-merge + kalite):

- Require a pull request before merging
- Require status check: **check**
- Allow auto-merge ✅
- Do not allow bypassing the above settings (isteğe bağlı)

**Not:** Cursor PR’ları `auto-merge-cursor` ile squash edilir; koruma yoksa workflow doğrudan merge de dener.

## Açık kaynak (Faz 5)

- Settings → Change visibility → Public
- `LICENSE` zaten MIT

## Doğrulama

1. `cursor/*` dalında küçük bir PR → **check** yeşil
2. **auto-merge-cursor** merge veya auto-merge kuyruğu
3. `main` push → **deploy** artifact
