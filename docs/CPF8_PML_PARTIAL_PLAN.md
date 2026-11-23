# CPF-8 Performance / Memory / Lighthouse — kısmi parity (PML-0…PML-5)

**Kontrat:** `cpf8-pml-partial-plan-v1` · **Yeniden ölçüm:** `cpf8-pml-remeasure-v1` · **IPC:** `shell_devtools_parity_status` → `pml_*`, `pml_saha_legacy_band_*`

## Yeniden ölçüm (remote kısmi · tam parity hedeflenmez)

| Boyut | Eski saha (PML-0) | Varsayılan bugün (PML-5) | Not |
|-------|-------------------|---------------------------|-----|
| Motor | **~45–60%** | **58%** (`pml_engine_percent`) | CEF sürümüne bağlı |
| Uygulama içi | **~45–60%** (remote attach) | **72%** tavan (`pml_in_app_percent`) | Dock + ⌥⌘P/M/L |
| Rakip UX | **~45–60%** | **72%** cap (`pml_competitor_ux_percent`) | `full_parity_targeted=false` |
| Lighthouse | remote kısmi | gömülü dock + `lh_remote` yedek | Audit derinliği sınırlı |

Legacy rubrik: paneller kapalı (`LERTIVAINT_DEVTOOLS_PML_PANEL=0`) → in-app **52%**, UX katalog ile **60%** (45–60 bandında).

**Verify:** `verify-cpf8-pml1-remeasure.mjs`

## “Gömülü panel” ne demek?

| Kavram | Anlam |
|--------|--------|
| **Gömülü** | Kabukta aynı DevTools dock iframe’i — `inspector.html?ws=…&panel=lighthouse` (Console/Network gibi). |
| **Remote** | Harici Chrome, PSI veya `lighthouse` CLI — ek yedek; rubrikte `lighthouse_remote_partial_ready`. |
| **Tam parity değil** | Audit’in tüm modları (timespan, kategori derinliği) CEF + remote frontend pin’ine bağlı; rubrik tavanı **72%**. |

Önceki “gömülü panel yok” ifadesi **henüz kabuğa bağlanmamıştı** anlamındaydı; teknik olarak Chrome DevTools Frontend Lighthouse sekmesini destekler.

---

| Boyut | PML tavan | Eski PML-0 |
|-------|-----------|------------|
| Motor | **58%** | ~45–60% |
| Uygulama içi | **72%** | ~52% |
| Rakip UX | **72%** cap | ~55–60% |
| Lighthouse UI | **gömülü dock** (PML-5) | yalnızca remote işaret |

**Verify:** `verify-cpf8-pml0-partial-rubric.mjs`

---

## PML-5 — Lighthouse gömülü ✓

- `shell_page_lighthouse_frontend` · `devtools-dock-lighthouse` · **⌥⌘L**
- Fixture: `lighthouse_embedded_marker`
- Kapatma: `LERTIVAINT_DEVTOOLS_LIGHTHOUSE_PANEL=0` / `LERTIVAINT_DEVTOOLS_LIGHTHOUSE_SHORTCUT=0`

(PML-0…PML-4: Performance/Memory — önceki maddeler aynı.)