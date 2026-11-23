# CPF-8 Page Network — rakip UX %100 (NW-0…NW-4)

**Kontrat:** `cpf8-page-network-100-plan-v1` · **Ölçüm:** `shell_devtools_parity_status` → `network_engine_percent`, `network_in_app_percent`, `network_competitor_ux_percent`

| Boyut | NW-4 (bugün) | Eski NW-0 |
|-------|----------------|-----------|
| Motor (CEF Network) | **100%** (hedef; derinlik CEF sürümüne bağlı) | ~75–85% saha bandı |
| Uygulama içi Network paneli | **100%** | **~80%** |
| Rakip UX (Chrome Network) | **100%** | ~92–97% |

Uzaktan CDP ile Network mümkündür; Chrome’daki tek pencerede dock için `panel=network` + kabuk dock + kısayol gerekir.

Üst plan: [CPF8_PAGE_CONSOLE_100_PLAN.md](CPF8_PAGE_CONSOLE_100_PLAN.md) (paylaşılan dock/CDP).

---

## NW-0 — Rubrik (~80% legacy) ✓

Inspect fixture + `CPF8_NETWORK_IN_APP_LEGACY_PERCENT` (80).

**Verify:** `verify-cpf8-nw0-network-rubric.mjs`

---

## NW-1 — `panel=network` URL ✓

`shell_page_network_frontend` · dock **Network** düğmesi.

---

## NW-2 — Paylaşılan dock ✓

`devtools-dock-network` (Elements/Console ile aynı iframe yüzeyi).

---

## NW-3 — Network smoke ✓

`window.CPF8_NETWORK_SMOKE` + `fetch` — `cpf8-inspect-fixture.json` · `cpf8-nw-page-network-100-v1`.

---

## NW-4 — ⌥⌘N + %100 ✓

Rubrik `network_in_app_percent` = **100**; `network_signoff_ready` (DT-5 strict + production gate).

Kapatma: `LERTIVAINT_DEVTOOLS_PAGE_NETWORK_PANEL=0` veya `LERTIVAINT_DEVTOOLS_PAGE_NETWORK_SHORTCUT=0`.