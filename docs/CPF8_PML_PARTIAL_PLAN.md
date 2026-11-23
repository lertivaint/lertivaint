# CPF-8 Performance / Memory / Lighthouse — kısmi parity (PML-0…PML-4)

**Kontrat:** `cpf8-pml-partial-plan-v1` · **Ölçüm:** `shell_devtools_parity_status` → `pml_*`

**Önemli:** Tam Chrome/Lighthouse parity **hedeflenmiyor**. Tavan kasıtlı olarak **72%** (in-app + rakip UX).

| Boyut | PML-4 (bugün) | Eski PML-0 |
|-------|----------------|------------|
| Motor (CEF Performance/Memory) | **58%** hedef | ~45–60% |
| Uygulama içi dock | **72%** | **~52%** |
| Rakip UX | **72%** (cap) | ~55–60% |
| Lighthouse | remote kısmi işaret | remote |

Lighthouse için gömülü `panel=` yok; fixture `lighthouse_remote_marker` + harici Chrome/CLI akışı.

---

## PML-0 — Rubrik (~52% legacy) ✓

**Verify:** `verify-cpf8-pml0-partial-rubric.mjs`

---

## PML-1 — `panel=performance` / `panel=memory` ✓

`shell_page_performance_frontend` · `shell_page_memory_frontend`

---

## PML-2 — Dock düğmeleri ✓

`devtools-dock-performance` · `devtools-dock-memory`

---

## PML-3 — Smoke ✓

`performance.measure` + `performance.memory` + Lighthouse remote marker — `cpf8-pml-partial-v1`

---

## PML-4 — ⌥⌘P / ⌥⌘M + signoff ✓

`pml_signoff_ready` (strict DT-5); `full_parity_targeted` = **false**.

Kapatma: `LERTIVAINT_DEVTOOLS_PML_PANEL=0` veya `LERTIVAINT_DEVTOOLS_PML_SHORTCUT=0`.