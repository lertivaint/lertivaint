# CPF-8 Elements/DOM — rakip UX %100 planı (ED-0…ED-4)

**Kontrat:** `cpf8-elements-dom-100-plan-v1` · **Ölçüm:** `shell_devtools_parity_status` → `elements_engine_percent`, `elements_in_app_percent`, `elements_competitor_ux_percent`

| Boyut | ED-4 (bugün) | Hedef |
|-------|----------------|-------|
| Motor (Chromium/CEF DOM) | **100%** | 100% |
| Uygulama içi Elements çekmecesi | **100%** (dock + kısayollar) | 100% |
| Rakip UX (Chrome Elements) | **100%** (strict signoff ile) | 100% |

**Neden gömülü panel yok (kısa):** CPF-8 önce güvenli remote debugging (9222, opt-in) ile kapandı; kabuk Tauri + sayfa CEF ayrımında tam DevTools Frontend henüz kabula bağlanmadı. `shell_open_web_inspector` yalnızca **kabuk** WK konsoludur — **sayfa DOM** değildir.

Üst plan: [CPF8_DEVTOOLS_FIELD_100_PLAN.md](CPF8_DEVTOOLS_FIELD_100_PLAN.md) (DT-0…DT-6) · Rakip ölçek C: [DEVTOOLS_COMPETITOR_PARITY.md](DEVTOOLS_COMPETITOR_PARITY.md).

---

## ED-0 — Ölçüm ve boşluk kilidi ✓ (bu dal)

| # | İş | Çıktı |
|---|-----|--------|
| 0.1 | Bu plan + COMPETITOR_UX Elements satırı | `docs/CPF8_ELEMENTS_DOM_100_PLAN.md` |
| 0.2 | IPC alanları + `cpf8_elements_dom_status` | `lertiva-core` + `shell_devtools_parity_status` |
| 0.3 | Developer Hub: bilinen sorun + parity gap “CPF-8 Elements/DOM” | `shell_developer_cursor_bundle` |

**Verify:** `node scripts/verify-cpf8-ed0-elements-rubric.mjs`

---

## ED-1 — Sıfır sürtünmeli sayfa inspector’ı (~18% → ~92% in-app) ✓

| # | İş | Durum |
|---|-----|--------|
| 1.1 | `GET …/json/list` → aktif sekme `webSocketDebuggerUrl` | ✓ |
| 1.2 | `shell_open_page_devtools` — opt-in + localhost gate | ✓ `page-devtools` penceresi |
| 1.3 | Ayarlar: kabuk vs sayfa ipucu + **Sayfa Elements inspector** | ✓ |

**Verify:** `verify-cpf8-ed1-page-inspector.mjs` (`cpf8-ed1-page-inspector-v1`). Rubrik: `elements_in_app_percent` = 92; kapatmak için `LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_IN_APP=0`.

---

## ED-2 — Dock / bölünmüş görünüm (~92% → ~96%) ✓

| # | İş | Durum |
|---|-----|--------|
| 2.1 | `viewport-page` + `devtools-dock` (resize) | ✓ |
| 2.2 | `shell_page_devtools_frontend` + dock iframe | ✓ |
| 2.3 | Sekme değişince mismatch + **Bu sekmeye bağlan** | ✓ |

**Verify:** `verify-cpf8-ed2-devtools-dock.mjs` (`cpf8-ed2-devtools-dock-v1`). Rubrik: `elements_in_app_percent` = 96; kapatmak için `LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_DOCK=0`.

---

## ED-3 — Elements derinlik + DOM smoke (~96% → ~99%) ✓

| # | İş | Durum |
|---|-----|--------|
| 3.1 | `fixtures/cpf8-dom-inspect-smoke.html` (light + shadow + iframe) | ✓ |
| 3.2 | `cpf8-inspect-fixture.json` DOM smoke kontratı + seçiciler | ✓ |
| 3.3 | Dock/ayarlar: **DOM smoke** → fixture + dock attach | ✓ |

**Verify:** `verify-cpf8-ed3-elements-dom-smoke.mjs` (`cpf8-ed3-elements-dom-smoke-v1`). Rubrik: `elements_in_app_percent` = 99; kapatmak için `LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_DEPTH=0`.

---

## ED-4 — Kısayol + strict signoff (%100) ✓

| # | İş | Durum |
|---|-----|--------|
| 4.1 | **F12** → `shell_page_devtools_frontend` dock | ✓ |
| 4.2 | **⌥⌘I** — port açıksa dock, değilse mevcut runtime paneli | ✓ |
| 4.3 | Rubrik **100%** + `elements_dom_signoff_ready` (DT-5 strict + üretim kapısı) | ✓ |

**Verify:** `verify-cpf8-ed4-elements-shortcut.mjs` (`cpf8-ed4-elements-shortcut-v1`). Kısayolu kapatmak: `LERTIVAINT_DEVTOOLS_PAGE_INSPECTOR_SHORTCUT=0`.

**Program durumu:** `elements_dom_next_phase` = `complete`.

---

## Rubrik (ED-0)

| Alan | Anlam |
|------|--------|
| `elements_engine_percent` | CEF/Chromium DOM motoru (sabit 100) |
| `elements_in_app_percent` | Gömülü sayfa Elements UX (ED-0: 18) |
| `elements_competitor_ux_percent` | Rakip bandı (~90 katalog hazır + harici attach) |
| `page_inspector_in_app_ready` | `shell_open_page_devtools` hazır (ED-1) |
| `elements_remote_attach_only` | true iken harici Chrome gerekli |
| `elements_dom_next_phase` | Sıradaki faz (`ED-1`) |