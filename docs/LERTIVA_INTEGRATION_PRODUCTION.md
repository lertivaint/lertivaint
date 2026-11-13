# Lertiva entegrasyon — üretim (E6)

## Zip / Arc / Page

- Kayıt: `integrations/lertiva-bootstrap::default_hub()` — üç handler (zip, arc, page).
- Masaüstü: `lertiva://` omnibox → `ShellState::navigate_lertiva` → `IntegrationHub::dispatch`.
- Doğrulama: `cargo test -p lertiva-integration-bootstrap all_products_dispatch`.

## Production HTTP + auth

- Env: `LERTIVAINT_INTEGRATION_SERVER_TOKEN` (veya staging `LERTIVAINT_MOCK_SERVER_TOKEN`).
- `/v1/*` Bearer zorunlu (`lertiva-integration-http::guard`).

## Object store presign (prod smoke)

- Env: `LERTIVAINT_OBJECT_STORE_PRESIGN=1` veya `LERTIVAINT_OBJECT_STORE_SIGV4=1` (+ template/credentials).
- Gate: `lertiva_bridge::object_store_presign_prod_configured()`.

## Tauri

`invoke("lertiva_production_gate")` → `LertivaProductionGate`.

## Desktop v1 kapsamı

Mobil (E12) ve uzantılar (E10) v2 — bkz. [PROGRAM_DESKTOP_V1_SCOPE.md](PROGRAM_DESKTOP_V1_SCOPE.md).
