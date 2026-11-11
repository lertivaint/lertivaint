# Üretim Zip / Arc / Page servisleri

Dosya backend yerine HTTP (opsiyonel):

| Env | Örnek istek |
|-----|-------------|
| `LERTIVAINT_ZIP_SERVICE_URL` | `GET {base}/v1/preview?archive=demo.zip` |
| `LERTIVAINT_ARC_SERVICE_URL` | `GET {base}/v1/graph?route=graph` |
| `LERTIVAINT_PAGE_SERVICE_URL` | `GET {base}/v1/doc?doc=42` |

Yanıt: adaptörün ürettiği ile aynı JSON şema + `"source":"service"`.

Ayarlı değilse → `LERTIVAINT_DATA_ROOT` dosya yolu (ADR-009).
