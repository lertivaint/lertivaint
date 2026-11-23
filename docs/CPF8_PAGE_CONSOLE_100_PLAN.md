# CPF-8 Page Console — rakip UX %100 (CN-0…CN-4)

**Kontrat:** `cpf8-page-console-100-plan-v1` · **Ölçüm:** `shell_devtools_parity_status` → `console_engine_percent`, `console_in_app_percent`, `console_competitor_ux_percent`

| Boyut | CN-4 (bugün) | Eski CN-0 |
|-------|----------------|-----------|
| Motor (CEF `console.*`) | **100%** | 100% |
| Uygulama içi Console paneli | **100%** | **~90%** (~88–92 bandı) |
| Rakip UX (Chrome Console) | **100%** | ~90–100% |

Kabuk WK konsolu (`shell_open_web_inspector`) sayfa `console.log` değildir — sayfa Console için DevTools Frontend `panel=console` gerekir.

Üst plan: [CPF8_ELEMENTS_DOM_100_PLAN.md](CPF8_ELEMENTS_DOM_100_PLAN.md) (paylaşılan dock/CDP).

---

## CN-0 — Rubrik (~90% legacy) ✓

Inspect fixture + `CPF8_CONSOLE_IN_APP_LEGACY_PERCENT` (90).

**Verify:** `verify-cpf8-cn0-console-rubric.mjs`

---

## CN-1 — `panel=console` URL ✓

`shell_page_console_frontend` · dock **Console** düğmesi.

---

## CN-2 — Paylaşılan dock ✓

`devtools-dock-console` (Elements ile aynı iframe yüzeyi).

---

## CN-3 — Console smoke ✓

`window.CPF8_CONSOLE_SMOKE` + `console.log` — `cpf8-inspect-fixture.json` · `cpf8-cn-page-console-100-v1`.

---

## CN-4 — ⌥⌘J + %100 ✓

Rubrik `console_in_app_percent` = **100**; `console_signoff_ready` (DT-5 strict + production gate).

Kapatma: `LERTIVAINT_DEVTOOLS_PAGE_CONSOLE_PANEL=0` veya `LERTIVAINT_DEVTOOLS_PAGE_CONSOLE_SHORTCUT=0`.