# Üretim Zip / Arc / Page servisleri

Dosya backend yerine HTTP (opsiyonel):

| Env | Örnek istek |
|-----|-------------|
| `LERTIVAINT_ZIP_SERVICE_URL` | `GET {base}/v1/preview?archive=demo.zip&offset=0&limit=64` |
| `LERTIVAINT_ARC_SERVICE_URL` | `GET {base}/v1/graph?route=graph&offset=0&limit=64` |
| `LERTIVAINT_PAGE_SERVICE_URL` | `GET {base}/v1/doc?doc=42` |

Yanıt: adaptörün ürettiği ile aynı JSON şema + `"source":"service"`.

Ayarlı değilse → `LERTIVAINT_DATA_ROOT` dosya yolu (ADR-009).

### Uzak object store (ADR-027)

| Env | Örnek |
|-----|--------|
| `LERTIVAINT_OBJECT_STORE_URL` | `https://objects.example/lertivaint` → `GET …/arc/graph.json`, `GET …/demo.zip` |
| `LERTIVAINT_OBJECT_STORE_S3_COMPAT` | `1` + `s3://bucket` + `LERTIVAINT_S3_ENDPOINT` (path-style, ADR-047) |
| `LERTIVAINT_OBJECT_STORE_PRESIGN` | `1` + `LERTIVAINT_OBJECT_STORE_PRESIGN_TEMPLATE` (`{key}` placeholder, ADR-048) |
| `LERTIVAINT_CEF_ACCELERATED_FD` | `1` — CEF accelerated paint fd stand-in (dup memfd, ADR-048) |
| `LERTIVAINT_CEF_ACCELERATED_SHIM` | `1` — shim `navigate2` memfd accelerated callback (ADR-049) |
| `LERTIVAINT_OSR_FD_PRIME_SCM` | `1` + `LERTIVAINT_OSR_FD_RAW_BGRA=1` — SCM_RIGHTS shim fd (ADR-049) |
| `LERTIVAINT_OBJECT_STORE_SIGV4` | `1` + `LERTIVAINT_S3_ACCESS_KEY_ID` / `SECRET` / `REGION` / endpoint (ADR-049) |
| `LERTIVAINT_OSR_DMABUF_REAL_FD` | `1` — `drm_prime_fd` dup + linear modifier (ADR-050) |
| `LERTIVAINT_VULKAN_DMABUF_IMPORT` | `1` — Vulkan dma-buf import spike stage (ADR-050) |
| `LERTIVAINT_OBJECT_STORE_PRESIGN_IAM` | `1` + `PRESIGN_ALLOW_PREFIX`; optional `LERTIVAINT_S3_SESSION_TOKEN` (ADR-050) |
| `LERTIVAINT_DMA_BUF_IOCTL` | `1` — `DMA_BUF_IOCTL_SYNC` probe on prime fd (ADR-051) |
| `LERTIVAINT_WGPU_TEXTURE_BIND` | `1` — bind group on CPU upload path (ADR-051) |
| `LERTIVAINT_OBJECT_STORE_STS` | `1` + `LERTIVAINT_STS_SESSION_JSON` (ADR-051) |
| `LERTIVAINT_OBJECT_STORE_IAM_POLICY_STRICT` | `1` — IAM + STS zorunlu (ADR-051) |
| `LERTIVAINT_DMA_BUF_EXPORTER` | `1` — single-plane exporter metadata (ADR-052) |
| `LERTIVAINT_WGPU_EXTERNAL_TEXTURE_BIND` | `1` + exporter — external texture bind spike (ADR-052) |
| `LERTIVAINT_STS_ASSUME_ROLE` | `1` + `ASSUME_ROLE_ARN` + `ASSUME_ROLE_MOCK_JSON` (ADR-052) |
| `LERTIVAINT_KMS_DMABUF_EXPORT` | `1` + `LERTIVAINT_DRM_DEVICE` (ADR-053) |
| `LERTIVAINT_WGPU_EXTERNAL_TEXTURE_API` | `1` — external texture descriptor metadata (ADR-053) |
| `LERTIVAINT_STS_ASSUME_ROLE_LIVE` | `1` + LocalStack `LERTIVAINT_STS_ENDPOINT` (ADR-053) |
| `LERTIVAINT_KMS_DUMB_BUFFER_IOCTL` | `1` — CREATE_DUMB ioctl probe (ADR-054) |
| `LERTIVAINT_WGPU_EXTERNAL_TEXTURE_CREATE` | `1` + API/bind — create spike (ADR-054) |
| `LERTIVAINT_STS_SIGV4_ASSUME_ROLE` | `1` + `STS_ASSUME_ROLE_LIVE` + AWS keys (ADR-054) |
| `LERTIVAINT_KMS_DUMB_BUFFER_PRIME` | `1` — PRIME_HANDLE_TO_FD (ADR-055) |
| `LERTIVAINT_WGPU_CREATE_EXTERNAL_TEXTURE` | `1` + dumb prime (ADR-055) |
| `LERTIVAINT_STS_CREDENTIAL_REFRESH` | `1` + `STS_SESSION_TTL_SECS` (ADR-055) |
| `LERTIVAINT_CEF_DUMB_BUFFER_HANDOFF` | `1` + dumb prime (ADR-056) |
| `LERTIVAINT_VULKAN_DUMB_PRIME_IMPORT` | `1` + `VULKAN_DMABUF_IMPORT` (ADR-056) |
| `LERTIVAINT_OBJECT_STORE_PRESIGN_403_REFRESH` | `1` + SigV4/presign (ADR-056) |
| `LERTIVAINT_CEF_ACCELERATED_DUMB_FD` | `1` + dumb prime (ADR-057) |
| `LERTIVAINT_VULKAN_IMPORT_MEMORY_FD_KHR` | `1` + dumb prime (ADR-057) |
| `LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF` | `1` + `REFRESH_MAX` / `BACKOFF_MS` (ADR-057) |
| `LERTIVAINT_CEF_REAL_DMABUF_FD` | `1` + accelerated chain (ADR-058) |
| `LERTIVAINT_VULKAN_MEMORY_BIND` | `1` + real/dumb prime (ADR-058) |
| `LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_EXPONENTIAL` | `1` — 2^n backoff (ADR-058) |
| `LERTIVAINT_CEF_FD_PRIME_SCM` | `1` + `CEF_REAL_DMABUF_FD` (ADR-059) |
| `LERTIVAINT_VULKAN_BIND_IMAGE_MEMORY2` | `1` + real/dumb prime (ADR-059) |
| `LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_JITTER` | `1` + optional `JITTER_MS` (ADR-059) |
| `LERTIVAINT_SERVICE_TOKEN` | Bearer (object GET) |

`LERTIVAINT_DATA_ROOT` yerine object URL ayarlıysa adaptörler `source: "object_store"` döner.

## Üretim HTTP sunucusu

Dosya backend + zorunlu Bearer: `apps/integration-production-server`.

| Env | Açıklama |
|-----|----------|
| `LERTIVAINT_DATA_ROOT` | Zip/Arc/Page fixture kökü (zorunlu) |
| `LERTIVAINT_INTEGRATION_SERVER_TOKEN` | `/v1/*` Bearer (zorunlu) |
| `LERTIVAINT_PRODUCTION_SERVER_BIND` | varsayılan `0.0.0.0` |
| `LERTIVAINT_PRODUCTION_SERVER_PORT` | varsayılan `9765` |

```bash
node scripts/run-integration-production-server.mjs
```

Docker: `deploy/docker/Dockerfile.integration-production` (runtime’da token secret ile verilir).

## Yerel mock HTTP sunucusu

Geliştirme için aynı uç noktaları sunan ikili: `apps/integration-mock-server` (token opsiyonel).

```bash
node scripts/run-integration-mock-server.mjs
```

Varsayılan dinleme: `127.0.0.1:9765` (`LERTIVAINT_MOCK_SERVER_PORT` ile değişir). Sunucu sürecinde servis URL env’leri **ayarlamayın** — istekler doğrudan Zip/Arc/Page adaptörlerinin dosya backend’ine gider; masaüstü veya test ise yukarıdaki `export` satırlarıyla bu mock’a yönlendirilir.

Ek uç: `GET /health` → `{"ok":true}`.

## Staging güvenliği (ADR-017)

| Env | Açıklama |
|-----|----------|
| `LERTIVAINT_MOCK_SERVER_TOKEN` | Mock’ta `/v1/*` için Bearer (ayarlıysa) |
| `LERTIVAINT_INTEGRATION_SERVER_TOKEN` | Üretim sunucuda Bearer (mock ile aynı guard) |
| `LERTIVAINT_SERVICE_TOKEN` | İstemci (`service_get`) Bearer gönderir |
| `LERTIVAINT_MOCK_SERVER_MAX_URL` | İstek URL üst sınırı (varsayılan 4096) |

Konteyner / küme: `docs/DEPLOY_SERVICES.md` (`LERTIVAINT_MOCK_SERVER_BIND=0.0.0.0`).
