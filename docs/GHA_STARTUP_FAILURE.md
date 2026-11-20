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

1. **Settings → Actions → General:** Actions’ı kapat, kaydet; tekrar aç (orphan kuyruğunu sıfırlar).
2. **#925 sonrası sözleşme (main’de):** `push-health.yml` `main` push; `deploy.yml` yalnızca `workflow_run` (+ elle `workflow_dispatch`). `deploy` artık doğrudan `push` dinlemez — çift run önlenir.
3. **Doğrulama:** `main` push sonrası Actions’ta **push-health** run’ı görünmeli (yeşil). Ardından **deploy** `workflow_run` ile tetiklenir. Yalnızca 0 sn boş isimli `BuildFailed` / `startup_failure` görüyorsan orphan hâlâ blokluyor — adım 1 veya 5.
4. **Elle (orphan devam ederken):** Actions → **push-health** → Run workflow (`main`); yeşil olunca **deploy** zinciri tetiklenir. Alternatif: Actions → **deploy** → Run workflow. Agent / integration token’ları `workflow_dispatch` için genelde **403** verir.
5. **Support:** repo `lertivaint/lertivaint`, orphaned workflow id `417438317`, örnek run `44528771140` (SHA `534acf9d`, PR #925 merge), eski örnek `44523051649`, son başarılı deploy ~2026-11-13.

Support şablonu: orphaned deleted workflow `BuildFailed` blocks all push/PR events; DELETE/DISABLE API 404/403; request purge of workflow registration id `417438317`.