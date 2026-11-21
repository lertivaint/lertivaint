# CPF-4 kabuk — Chrome **gerçek** günlük sürücü %100 (W9…W14)

**Bağlam:** [CPF4_SHELL_CHROME_100.md](CPF4_SHELL_CHROME_100.md) W1–W8 **mühendislik + hissedilen taban** kapısını kapattı (~**78%** reel Chrome hissi, Mac operatörü olmadan **74%** taban). W8 `felt-percent=100` **iç rubrik**dir; Chrome parity %100 değildir.

**Hedef:** Boyut tablosunda kabuk satırı **gerçek kullanıcı %100** — `COMPETITOR_UX_100_PHASED_PLAN.md` kapanış kriterleri + Mac günlük sürücü blocker = 0.

**Disiplin (değişmez):**

- Her dalga: `cursor/cpf4-shell-chrome-100-wN-7ba5` → `verify-cpf4-shell-chrome-100-waveN.mjs` → Rust `cpf4_shell_chrome_100_wN_ready()` → Playwright e2e → merge.
- **Mac operatör** maddesi yeşil olmadan dalga kapanışı yok (W10, W14 zorunlu).
- Yüzde iddiası yalnızca bu dosyadaki **kapanış sütunu** ile güncellenir.

## Ölçek (reel his, Chrome = %100)

| Kilometre taşı | Hedef his | Zorunlu kanıt |
|----------------|-----------|----------------|
| M0 (bugün, W8 merge) | **74–78%** | W8 verify zinciri |
| M1 (W9–W10) | **82–86%** | Profil derinliği + Mac multi-window golden |
| M2 (W11–W12) | **90–93%** | Menü/context + animasyon bütçesi |
| M3 (W13) | **96–98%** | Edge-case matrisi |
| M4 (W14) | **100%** | 14 günlük operatör rubrik + güncellenmiş UX tablosu |

---

## Dalga özeti

| Dalga | Odak | Hissedilen kazanç | Verify |
|-------|------|-------------------|--------|
| **W9** | Profil / ayar **Chrome derinliği** (ağaç, startup, izolasyon UI) | +4–5% | `verify-cpf4-shell-chrome-100-wave9.mjs` |
| **W10** | Çoklu pencere **Mac üretim doğrulama** (persist, ⌘⇧N, cap) | +4–5% | `verify-cpf4-shell-chrome-100-wave10.mjs` |
| **W11** | Menüler, context, kısayol gösterimi (overflow + sağ tık) | +3–4% | `verify-cpf4-shell-chrome-100-wave11.mjs` |
| **W12** | İnce UI: animasyon, yoğunluk, panel geçişleri (60 Hz bütçe) | +3–4% | `verify-cpf4-shell-chrome-100-wave12.mjs` |
| **W13** | Edge case: dar pencere, tab limit, offline, izin akışı | +3–4% | `verify-cpf4-shell-chrome-100-wave13.mjs` |
| **W14** | **Reel %100 kapanış** — operatör rubrik + doc kalibrasyon | kapanış | `verify-cpf4-shell-chrome-100-wave14.mjs` |

---

## W9 — Profil / ayar derinliği

**Problem:** W5 arama hub + rozet var; Chrome’daki **ayar ağacı**, başlangıç modu, profil izolasyonu ve güvenlik hub’ı günlük sürücüde “tam” hissettirmiyor (~72–80% alt boyut).

### İş paketleri

| # | İş | Rakip karşılığı | Çıktı |
|---|-----|-----------------|--------|
| 9.1 | Ayar **kategori ağacı** (Privacy, Appearance, On startup, Downloads…) — arama sonuçlarında scroll-to + highlight | `chrome://settings` | `#shell-settings-panel` bölümleri + `data-settings-category` |
| 9.2 | **Startup modu** UI: “Continue where you left off” / “Open NTP” / “Specific URLs” — persist round-trip | Chrome startup | `shell_profiles` + ayar paneli |
| 9.3 | **Profil yönetimi** yüzeyi: liste, yeniden adlandır, aktif profil, dizin izolasyonu **operatör metni** (yol göster, kopyala) | Chrome profiles | Panel + `CPF4R4` IPC |
| 9.4 | Güvenlik hub bağlantıları: site izinleri, sandbox özeti, mixed content (mevcut CPF5R3 ile link) | Chrome Privacy and security | Hub pill’leri |
| 9.5 | **Operatör yeşili W9:** `settings_depth_ready` + `profile_isolation_surface_ready` | — | `data-cpf4-shell-chrome-100-settings-depth-operator-green` |

### Teknik

- **UI:** `apps/explorer-desktop/ui/main.js` (settings panel), `shell-chrome.js` (`syncChromeShellChrome100W9Markers`)
- **Rust:** `crates/lertiva-shell/src/cpf4_shell_chrome_100.rs` — `w9_ready()` → `cpf4r4_competitor_contract_ready()` + doc string gates
- **e2e:** mock `shell_profiles_parity_status` geniş fixture; ayar araması “zoom”, “startup”, “profile”
- **Kapanış:** `node scripts/verify-cpf4-shell-chrome-100-wave9.mjs` + `verify-cpf4r4-profiles.mjs` zinciri

---

## W10 — Çoklu pencere Mac doğrulama

**Problem:** W6 işaretleri ve CI mock yeşil; **gerçek** ikinci pencere, ayrı `shell-state.json`, ⌘⇧N ve cap=8 Mac günlük sürücüde kanıtlanmalı.

### İş paketleri

| # | İş | Rakip karşılığı | Çıktı |
|---|-----|-----------------|--------|
| 10.1 | `scripts/mac-cpf4-multi-window-golden.mjs` (veya smoke eklentisi): spawn → 2. pencere label → persist yolu assert | Chrome new window | stamp dosyası |
| 10.2 | İkincil pencerede **yeni sekme oturumu** + kapat/aç → `profiles/.../windows/<label>/shell-state.json` | Chrome session | checklist #8 |
| 10.3 | **Cap 8** UX: 9. pencere denemesinde kullanıcı mesajı (toast/banner) | Chrome soft limit | UI + shell |
| 10.4 | Linux CI: mevcut e2e; Mac: smoke **zorunlu** (verify script Mac’te koşulunca gate, yoksa warn + operatör kartı) |
| 10.5 | **Operatör yeşili W10:** `mac_multi_window_golden_ready` | — | `data-cpf4-shell-chrome-100-mac-windows-operator-green` |

### Teknik

- **Rust:** `cpf4r6_windows.rs` fixture genişletme (mac golden flag)
- **UI:** W6 pill + toast metinleri i18n
- **Docs:** `SHELL_DAILY_DRIVER_CHECKLIST.md` #8 alt maddeler
- **Kapanış:** wave10 verify + `bash scripts/mac-explorer-shell-daily-driver-smoke.sh` içinde multi-window adımı **fail-hard**

---

## W11 — Menüler, context, kısayol gösterimi

**Problem:** Overflow ve toolbar var; Chrome’daki **tutarlı menü hiyerarşisi**, bağlam menüleri ve kısayol sütunu eksik (~65–75% ince UI).

### İş paketleri

| # | İş | Rakip karşılığı | Çıktı |
|---|-----|-----------------|--------|
| 11.1 | Overflow menü **grupları** (New tab/window/incognito-stub, Zoom, Downloads, Bookmarks, Settings) — ayırıcılar | Chrome ⋮ menu | `product-premium.css` + DOM sırası |
| 11.2 | Sekme **context menu**: kapat, kapat diğerleri, yeniden yükle, pin, grup taşı (mevcut IPC bağla) | Chrome tab menu | `#tab-context-menu` |
| 11.3 | Yer imi / indirme satırı **context** (aç, sil, klasöre taşı) | Chrome | bağlı handlers |
| 11.4 | Menü öğelerinde **kısayol etiketi** (`Ctrl+Shift+N` platform-aware) | Chrome | `data-shortcut-label` |
| 11.5 | Klavye turu snapshot: menüden focus trap yok | a11y | mevcut tour + assert |

### Teknik

- **UI:** `shell-chrome.js` context binders; overflow `initChromeOverflowMenu`
- **e2e:** sağ tık tab → menü görünür → action mock invoke
- **Kapanış:** wave11 + `verify-cpf4-shell-parity.mjs` klavye maddeleri

---

## W12 — İnce UI: animasyon ve yoğunluk

**Problem:** CPF4R-5 beş boyutta fixture %100; canlıda geçişler, sekme sürükleme ve panel açılışı “Chrome gibi” değil.

### İş paketleri

| # | İş | Rakip karşılığı | Çıktı |
|---|-----|-----------------|--------|
| 12.1 | Tab reorder **ghost** + drop indicator (mevcut W2 üzerine CSS motion, `prefers-reduced-motion`) | Chrome tabs | class + token |
| 12.2 | Yan panel / ayarlar **scrim fade** ≤150ms; side panel slide | Chrome | mevcut scrim güçlendirme |
| 12.3 | Omnibox focus **expand** micro-transition (layout shift yok) | Chrome | CSS only |
| 12.4 | Toolbar **density** switch: compact ↔ comfortable (ayar + token) | Chrome | `toolbar_density_token` |
| 12.5 | Performans bütçesi: animasyon açıkken scroll jank assert yok (CPF-3 ile çakışma kontrolü) | — | doc notu PR’da |

### Teknik

- **CSS:** `product-premium.css` — `@media (prefers-reduced-motion: reduce)` zorunlu
- **Operatör:** `data-cpf4-shell-chrome-100-motion-tokens` + `cpf4r5` rubrik genişletme (opsiyonel 6. boyut)

---

## W13 — Edge case matrisi

**Problem:** Mutlu yol yeşil; dar viewport, tab limiti, offline, izin istemi günlük blocker çıkarabilir.

### İş paketleri

| # | İş | Rakip karşılığı | Çıktı |
|---|-----|-----------------|--------|
| 13.1 | **Dar pencere** (<1024): W1 overflow + sekme overflow menüsü boş kalmama | Chrome | Playwright 800px |
| 13.2 | **Tab limit** mesajı (mevcut NAV_ERROR) kullanıcı dilinde + odak yönetimi | Chrome | i18n + test |
| 13.3 | **Offline / captive** bar (basit): `navigator.onLine` + NTP’de banner | Chrome dinosaur öncesi bar | minimal strip |
| 13.4 | Site izni istemi shell’de **modal sırası** (settings panel ile çakışma yok) | Chrome | e2e sıra |
| 13.5 | Çoklu pencere + restore **çapraz**: ikincil pencere kill → restore banner doğru pencerede | Chrome | Mac manuel + Linux mock |

### Teknik

- **e2e:** `cpf4-shell-chrome-100-w13.spec.mjs` — viewport matrix
- **Rust gate:** `w13_ready()` doc + js string checks

---

## W14 — Reel %100 kapanış

**Problem:** İç rubrik 100 ≠ rakip 100; ürün tablosu ve operatör günlüğü güncellenmeli.

### İş paketleri

| # | İş | Çıktı |
|---|-----|--------|
| 14.1 | **Operatör rubrik genişletilmiş** (W9–W13 maddeleri, 0–10, hedef ortalama ×10 = **100**) | `docs/CPF4_SHELL_CHROME_OPERATOR_RUBRIC.md` |
| 14.2 | Mac **14 gün** veya min **5 oturum** günlük sürücü log şablonu; blocker listesi boş | operatör artefakt |
| 14.3 | `COMPETITOR_UX_100_PHASED_PLAN.md` kabuk satırı: **~78% → 100%** (kapanış tarihi) | doc |
| 14.4 | `verify-real-competitor-ux.mjs` R5 checklist **tam** yeşil | script |
| 14.5 | `cpf4_shell_chrome_100_real_ready()` — W14 + CPF4R7 + real-competitor | Rust |
| 14.6 | W14 **felt** ayrı ölçek: `data-cpf4-shell-chrome-100-real-percent` (operatör girer veya smoke stamp) | HTML stamp |

### Kapanış komutu

```bash
node scripts/verify-cpf4-shell-chrome-100-wave14.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w14
node scripts/verify-real-competitor-ux.mjs
bash scripts/mac-explorer-shell-daily-driver-smoke.sh "/Applications/Lertivaint Explorer.app"
```

**Program kapanışı:** W14 merge sonrası CPF-4 kabuk boyutu `COMPETITOR_UX_100_PHASED_PLAN.md` tablosunda **100%** yazılır; iddia yalnızca 14.1–14.6 tamam ise geçerli.

---

## Bağımlılık sırası

```text
W9 (profil) ──┐
W10 (Mac pencere) ──┼──► W11 (menü) ──► W12 (motion) ──► W13 (edge) ──► W14 (signoff)
CPF4R4 / R6 ──┘
```

- W10, W9 ile **paralel** başlayabilir; W14 öncesi ikisi de merge olmalı.
- W12, CPF-3 fluidity regresyonu için `npm run check` + isteğe bağlı Mac scroll smoke.

---

## Her dalga için standart teslim listesi

1. `docs/CPF4_SHELL_CHROME_100.md` tablo satırı (W9…)
2. `docs/SHELL_COMPETITOR_PARITY.md` satırı
3. `apps/explorer-desktop/ui/shell-chrome.js` — `syncChromeShellChrome100WNMarkers` + operatör yeşili
4. `crates/lertiva-shell/src/cpf4_shell_chrome_100.rs` — `wN_ready()` + test
5. `scripts/verify-cpf4-shell-chrome-100-waveN.mjs` (önceki dalga zinciri)
6. `e2e/cpf4-shell-chrome-100-wN.spec.mjs`
7. Mac operatör maddesi (W10, W14 zorunlu; diğerlerinde PR notu)

---

## Sıradaki uygulama adımı

**W9** ile başla: profil/ayar derinliği — kullanıcı “sırayla devam edelim” dediğinde `cursor/cpf4-shell-chrome-100-w9-7ba5`.

**İlgili:** [SHELL_DAILY_DRIVER_CHECKLIST.md](SHELL_DAILY_DRIVER_CHECKLIST.md) · [CPF4_SHELL_CHROME_100.md](CPF4_SHELL_CHROME_100.md) · [COMPETITOR_UX_100_PHASED_PLAN.md](COMPETITOR_UX_100_PHASED_PLAN.md) CPF-4