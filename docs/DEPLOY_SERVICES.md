# Integration servisleri — Docker / Kubernetes

`integration-mock-server` yerel geliştirme; `integration-production-server` staging/üretim (Bearer zorunlu). Aynı HTTP sözleşmesi: `docs/PRODUCTION_SERVICES.md`.

Staging Bearer: `LERTIVAINT_MOCK_SERVER_TOKEN` (sunucu) ve `LERTIVAINT_SERVICE_TOKEN` (istemci) — ADR-017.

## Docker

```bash
docker build -f deploy/docker/Dockerfile.integration-mock -t lertivaint/integration-mock:local .
docker run --rm -p 9765:9765 \
  -e LERTIVAINT_MOCK_SERVER_BIND=0.0.0.0 \
  lertivaint/integration-mock:local
```

Üretim imajı:

```bash
docker build -f deploy/docker/Dockerfile.integration-production -t lertivaint/integration-prod:local .
docker run --rm -p 9765:9765 \
  -e LERTIVAINT_INTEGRATION_SERVER_TOKEN="$TOKEN" \
  lertivaint/integration-prod:local
```

Compose (mock):

```bash
docker compose -f deploy/docker/docker-compose.integration-mock.yml up --build
```

Masaüstü / CLI:

```bash
export LERTIVAINT_ZIP_SERVICE_URL=http://127.0.0.1:9765
export LERTIVAINT_ARC_SERVICE_URL=http://127.0.0.1:9765
export LERTIVAINT_PAGE_SERVICE_URL=http://127.0.0.1:9765
```

## Kubernetes

```bash
kubectl apply -f deploy/k8s/integration-mock-server.yaml
```

İmajı önce registry’ye push edin (`image` alanını güncelleyin). Servis ClusterIP `:80` → pod `9765`.

## CEF OSR (renderer)

`cef_osr::ingest_on_paint_bgra` tam embed’de `OnPaint` buffer’ını IPC önizlemesine düşürür. Bugün `cef-dlopen` yolu `synthetic_paint_from_api_hash` kullanır — bkz. `docs/CEF_BUILD.md`, ADR-011.
