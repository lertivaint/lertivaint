# CPF-8 Page Sources / Breakpoint — rakip UX %100 (SB-0…SB-4)

**Kontrat:** `cpf8-page-sources-100-plan-v1` · **Ölçüm:** `shell_devtools_parity_status` → `sources_engine_percent`, `sources_in_app_percent`, `sources_competitor_ux_percent`

| Boyut | SB-4 (bugün) | Eski SB-0 |
|-------|----------------|-----------|
| Motor (CEF Debugger) | **100%** | 100% |
| Uygulama içi Sources/breakpoint | **100%** | **~82%** (~80–85 bandı) |
| Rakip UX (Chrome Sources) | **100%** | ~95–98% |

Uzaktan CDP ile breakpoint mümkündür; Chrome’daki tek tık akışı için `panel=sources` + dock + kısayol gerekir.

Üst plan: [CPF8_PAGE_CONSOLE_100_PLAN.md](CPF8_PAGE_CONSOLE_100_PLAN.md) (paylaşılan dock/CDP).

---

## SB-0 — Rubrik (~82% legacy) ✓

Inspect fixture + `CPF8_SOURCES_IN_APP_LEGACY_PERCENT` (82).

**Verify:** `verify-cpf8-sb0-sources-rubric.mjs`

---

## SB-1 — `panel=sources` URL ✓

`shell_page_sources_frontend` · dock **Sources** düğmesi.

---

## SB-2 — Paylaşılan dock ✓

`devtools-dock-sources` (Elements/Console ile aynı iframe yüzeyi).

---

## SB-3 — Breakpoint smoke ✓

`window.CPF8_SOURCES_BREAKPOINT_SMOKE` + `cpf8SourcesBreakpointSmoke` — `cpf8-inspect-fixture.json` · `cpf8-sb-sources-breakpoint-100-v1`.

---

## SB-4 — ⌥⌘S + %100 ✓

Rubrik `sources_in_app_percent` = **100**; `sources_signoff_ready` (DT-5 strict + production gate).

Kapatma: `LERTIVAINT_DEVTOOLS_PAGE_SOURCES_PANEL=0` veya `LERTIVAINT_DEVTOOLS_PAGE_SOURCES_SHORTCUT=0`.