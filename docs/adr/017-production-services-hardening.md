# ADR-017: Integration HTTP stub — staging hardening

## Durum

Kabul — mock / staging.

## Karar

1. **`LERTIVAINT_MOCK_SERVER_TOKEN`**: ayarlıysa `/v1/*` için `Authorization: Bearer …` zorunlu; `/health` her zaman açık.
2. **İstemci**: `LERTIVAINT_SERVICE_TOKEN` → `service_get` Bearer ekler.
3. **Limitler**: URL ≤ `LERTIVAINT_MOCK_SERVER_MAX_URL` (varsayılan 4096); sorgu parametreleri güvenli charset + 256 bayt.

Üretim servisleri bu kuralları kendi katmanında uygular; bu PR yalnızca stub + istemci sözleşmesini hizalar.
