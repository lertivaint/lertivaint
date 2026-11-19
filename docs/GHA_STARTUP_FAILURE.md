# GitHub Actions `startup_failure` / `BuildFailed`

## Belirti

`main` push sonrası tek bir run: workflow adı boş, path `BuildFailed`, süre 0sn, `startup_failure`. Gerçek `check` / `deploy` / `rust` run’ları oluşmaz.

## Kök neden

1. **Tetikleyici:** `pull_request.branches` içinde yüzlerce açık dal adı (Chrome P24 merge #724 civarı, ~142 satır).
2. **Sonuç:** GitHub Actions workflow yükleyicisi dosyayı reddeder → iç kayıt `path: BuildFailed`, `state: deleted` (ör. workflow id `417438317`) oluşur.
3. **Kalıcı etki:** Kayıt silinse bile olaylar bu hayalet kayda yönlenir; YAML düzeltmek (trim #834) tek başına yetmez.

## Depo tarafı önlem (kalıcı)

PR CI workflow’larında açık dal listesi yerine:

```yaml
pull_request:
  branches:
    - main
    - "cursor/**"
```

`node scripts/verify-gha-pr-base-contract.mjs` ve `verify-merge-deploy-gate.mjs` bunu zorlar.

## Kurtarma (sahip yapmalı)

Sırayla dene; biri işe yaramazsa GitHub Support:

1. **Settings → Actions → General:** Actions’ı kapat, kaydet; tekrar aç.
2. Bu PR’ı `main`’e merge et (küçük branch filtresi).
3. **`push-health` + `deploy`:** `main` push’ta `push-health` yeşil görünürse `deploy` `workflow_run` ile tetiklenir (orphan yalnızca boş run gösterse bile).
4. Elle: Actions → **deploy** → Run workflow (branch `main`) — agent token’ı genelde dispatch edemez.
5. **Support:** repo `lertivaint/lertivaint`, orphaned workflow id `417438317`, örnek run `44523051649`, son başarılı deploy ~2026-11-13.

Support şablonu: orphaned deleted workflow `BuildFailed` blocks all push/PR events; DELETE/DISABLE API 404/403; request purge of workflow registration id `417438317`.