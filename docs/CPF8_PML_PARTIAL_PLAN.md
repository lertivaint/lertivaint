# CPF-8 Performance / Memory / Lighthouse — kısmi parity (PML-0…PML-5)

**Kontrat:** `cpf8-pml-partial-plan-v1` · **Ölçüm:** `shell_devtools_parity_status` → `pml_*`, `lighthouse_*`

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