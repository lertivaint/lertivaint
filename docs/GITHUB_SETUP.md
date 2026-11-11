# GitHub ayarları (tek seferlik)

Cloud Agent’ın kullandığı token depo **admin** ayarlarını değiştiremeyebilir. Aşağıdakileri repo **Settings** üzerinden (veya sahip hesap ile `gh`) bir kez yapın.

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
