# Kabuk CPF-4 → %100 — gerçekçi faz planı (reel)

**Boyut:** sekme, omnibox, persist, a11y, profil/ayar derinliği, çoklu pencere, Chrome UI ince işleri.  
**Kaynak gerçeklik:** [REAL_COMPETITOR_MASTER_WAVES.md](REAL_COMPETITOR_MASTER_WAVES.md) — `verify-c*` yeşil ≠ Chrome günlük sürücü.

**İlişkili:** [COMPETITOR_UX_100_PHASED_PLAN.md](COMPETITOR_UX_100_PHASED_PLAN.md) **CPF-4**, [SHELL_PRODUCT_100.md](SHELL_PRODUCT_100.md) (S0–S10), [SHELL_CHROME_P1.md](SHELL_CHROME_P1.md) (S16–S19 profiller).

---

## Üç ölçek (karıştırma)

| Ölçek | Kabuk için anlamı | Bugün |
|-------|-------------------|--------|
| **C2 + verify-cpf4** | Kontrat, IPC, telemetry, tur snapshot | ✓ (repo kapısı) |
| **S0–S10 + Chrome P0–P50** | Özellik dalgaları + stub yasağı | ✓ (çoğu Linux/mock turda) |
| **Reel Chrome günlük sürücü** | macOS CEF bundle, çökme, çok pencere, `chrome://settings` alt kümesi | **~68–78%** |

Bu plan yalnızca **üçüncü ölçeği** %100’e taşır. C2/CPF-4 kapıları korunur; her faz **yeni verify + Mac operatör turu** ekler.

---

## Mevcut ~68–78% alt bileşenler (tahmini)

Ağırlıklar günlük sürücü (R5) için; toplam ~73% orta senaryo.

| Alt alan | Ağırlık | ~% | Kanıt / eksik |
|----------|---------|-----|----------------|
| Omnibox (nav, highlight, temel öneri) | 14% | 72% | `cpf4-r5` telemetry; HTTPS/kilit/typed vs search chip eksik |
| Sekme strip (DnD, pin, grup) | 16% | 70% | Rust + UI var; renkli grup, discard/mute, orta tık, scroll strip ince iş |
| Persist + bookmark bar | 12% | 75% | `profiles/{id}/shell-state.json` v39; CEF yolunda sık kayıt gecikmesi riski |
| Session restore | 10% | 60% | `shell_session_restore_snapshot` + telemetry; **çökme / dirty shutdown** akışı zayıf |
| İndirme rafı + kısayollar | 10% | 78% | S5/S6; Mac gerçek dosya açma operatör doğrulaması gerekir |
| Ayarlar paneli (S16–S18) | 12% | 65% | Ana sayfa, startup, zoom; **gizlilik, dil, site ayarları, içe/dışa aktarma** yok |
| Profil (S19) | 10% | 55% | `profiles.json` + env ile ikinci süreç; **UI profil seçici, avatar, guest** yok |
| Çoklu pencere | 8% | 25% | `LERTIVAINT_SHELL_PROFILE` dışında **`shell_open_window` / senkron odak** yok |
| a11y (kabuk chrome) | 8% | 70% | Mock tur + focus-visible; **canlı CEF + VoiceOver** matrisi eksik |

**CPF-4’ün bugün kapattığı:** `shell_chrome_parity_status`, session snapshot contract, omnibox highlight hook, tab DnD IPC — **ölçek 1**, reel % artışı sınırlı.

**SHELL_PRODUCT_100 “tamam” ile gerçeklik:** S7–S10 kodda var; **Mac bundled günlük sürücü** ile örtüşmediği sürece reel % ~75 tavan.

---

## Hedef %100 tanımı (kabul edilebilir)

Chrome’un tamamı değil; **günlük sürücü alt kümesi** ([SHELL_COMPETITOR_PARITY.md](SHELL_COMPETITOR_PARITY.md) + CPF-4 tablosu 4.1–4.7):

1. Omnibox: öneri sırası, güvenli/karma içerik göstergesi, URL highlight, Enter/Esc davranışı Chrome’a yakın.
2. Sekmeler: DnD, pin, grup (görsel), orta tık kapat, strip kaydırma.
3. Yer imi çubuğu: klasör + DnD + persist.
4. İndirme rafı: ilerleme, aç klasör, iptal — gerçek dosya yolu.
5. Klavye + ayarlar: C2 seti + genişletilmiş panel (startup, profil, indirme, diller).
6. Session: çökmeden sonra “önceki oturumu geri yükle” (Chrome benzeri prompt).
7. P40–P50 wave metadata canlı + **bundled** E2E yeşil.
8. **Çoklu pencere:** menü/shortcut ile ikinci pencere; profil başına ayrı state (veya dokümante edilmiş tek profil kuralı).
9. a11y: tablist/omnibox/dialog için VoiceOver smoke checklist geçer.

---

## Fazlar (CPF-4R-0 … CPF-4R-6)

Her faz: dal `cursor/cpf4r-{n}-*-7ba5`, `main` üzerine; kapanışta `npm run check` + faz verify + (son iki fazda) Mac operatör.

| Faz | Kod | Reel hedef | Odak | Bağımlılık |
|-----|-----|------------|------|------------|
| **CPF-4R-0** | Saha gerçekliği | 68→74% | Mac CEF bundled üzerinde 7 golden akış (NTP, nav, tab, persist reload, omnibox, back/forward, indirme); smoke JSON + `verify-cpf4r0-shell-mac-daily.mjs` | CPF-0 ship lock, CPF-1 render |
| **CPF-4R-1** | Omnibox R5 | 74→79% | 4.1: suggestion sırası, security state, typed URL vs search; `verify-cpf4r1-omnibox.mjs` + Playwright omnibox turu | 4R-0 |
| **CPF-4R-2** | Sekme + grup polish | 79→83% | 4.2: grup renk/collapse UI, pin strip, orta tık, wheel; `verify-cpf4r2-tabs.mjs` | 4R-0 |
| **CPF-4R-3** | Session + persist güven | 83→87% | 4.6: dirty shutdown bayrağı, restore prompt, persist flush CEF tick; `shell_session_crash_recovery` + test | 4R-0, persist path Mac |
| **CPF-4R-4** | Ayarlar + profil derinliği | 87→92% | 4.5 + S19 UI: profil switcher, yeni profil, chrome://settings alt kümesi (gizlilik, diller, site izinleri read-only başlangıç); `verify-cpf4r4-settings-profiles.mjs` | 4R-3 |
| **CPF-4R-5** | Çoklu pencere | 92→96% | Tauri `WebviewWindow` veya eşdeğer; `shell_open_window` / Cmd+Shift+N; profil kuralları dokümante; `verify-cpf4r5-multi-window.mjs` | 4R-4 |
| **CPF-4R-6** | a11y + mikro UI + kapanış | 96→100% | VoiceOver checklist, overflow menü ince iş, `verify-real-competitor-ux.mjs` **v2 (R5 shell)**; `verify-b2-shell-e2e.mjs` bundled; operatör 3 gün soak | 4R-1…5, CPF-1 |

**Reel %:** her faz sonunda operatör checklist puanı (aşağıda) ile kalibre edilir; CI tek başına %100 göstermez.

---

### CPF-4R-0 — Saha gerçekliği (detay)

**Çıktılar**

- `scripts/verify-cpf4r0-shell-mac-daily.mjs` — `explorer-bundled-smoke` veya mevcut mac smoke zincirine sekme/omnibox/persist assert.
- `docs/SHELL_DAILY_DRIVER_CHECKLIST.md` — operatör 7 madde.
- `shell_chrome_parity_status` içine `daily_driver_mac_ready: bool` (yalnızca smoke kanıtı varsa true).

**Kapanış**

```bash
node scripts/verify-cpf4r0-shell-mac-daily.mjs
node scripts/verify-cpf4-shell-parity.mjs
```

**Risk:** OSR/input/OSR dalgaları regresyonu — CPF-4R-0 fail ise 4R-1’e geçilmez.

---

### CPF-4R-1 — Omnibox (4.1)

| # | İş | Doğrulama |
|---|-----|-----------|
| 1.1 | Öneri: history + bookmark + arama birleşik sıra | unit + Playwright |
| 1.2 | Güvenli/kilit/karma içerik ikon durumları | mock + CEF smoke bir URL |
| 1.3 | URL highlight (mevcut) + copy/select all parity | cpf4 extend |
| 1.4 | `verify-cpf4r1-omnibox.mjs` | CI |

---

### CPF-4R-2 — Sekmeler (4.2)

| # | İş | Doğrulama |
|---|-----|-----------|
| 2.1 | Grup: renk şeridi, collapse strip | UI + persist alanı |
| 2.2 | Pin görünümü (ikon dar strip) | snapshot |
| 2.3 | Orta tık kapat, tab strip yatay scroll | Playwright |
| 2.4 | `verify-cpf4r2-tabs.mjs` | CI |

4.3 (bookmark bar DnD) burada veya 4R-0’da “bar açık” golden’a bağlanır — eksikse 4R-2 kapsamına alınır.

---

### CPF-4R-3 — Session (4.6) + persist

| # | İş | Doğrulama |
|---|-----|-----------|
| 3.1 | `last_exit_clean` + `SessionRestorePrompt` UI | Rust + UI |
| 3.2 | SIGKILL sonrası bir sonraki açılışta restore teklifi | Mac operatör (manuel checklist) |
| 3.3 | CEF yolunda `persist_if_enabled` flush politikası (nav commit + interval) | log assert smoke |
| 3.4 | `cargo test -p lertiva-shell session_restore` genişletme | CI |

---

### CPF-4R-4 — Ayarlar + profil (4.5, S19 derinlik)

| # | İş | Doğrulama |
|---|-----|-----------|
| 4.1 | Profil switcher (header veya ayarlar); yeni profil adı | `shell_profiles.rs` + Tauri |
| 4.2 | Ayarlar: gizlilik (çerez, history clear), diller (UI i18n mevcut hook) | panel + persist v40+ |
| 4.3 | Site izinleri paneli ile ayarlar çapraz link (read-only) | stub yasak script |
| 4.4 | Profil dışa aktar / içe aktar (JSON, S19 scope) | test fixture |
| 4.5 | `verify-cpf4r4-settings-profiles.mjs` | CI |

**Kapsam dışı (bilinçli):** chrome://flags, tam sync hesabı, extension izin matrisi (CPF-7).

---

### CPF-4R-5 — Çoklu pencere

| # | İş | Doğrulama |
|---|-----|-----------|
| 5.1 | `shell_open_window` / `shell_duplicate_window` Tauri API | IPC test |
| 5.2 | Menü: Yeni pencere; kısayol Cmd+Shift+N (mac) | i18n + E2E |
| 5.3 | Kurallar: aynı profil iki pencerede paylaşımlı state mi ayrı mı — ADR 1 sayfa | `docs/adr/` |
| 5.4 | `LERTIVAINT_SHELL_PROFILE` ile tutarlılık | env + UI test |
| 5.5 | `verify-cpf4r5-multi-window.mjs` | CI (headless iki pencere mümkün olduğu kadar) |

Bugün **0** `new_window` / `multi_window` kodu — bu faz en büyük reel sıçrama (özellikle tablo satırı %25 → ~90%).

---

### CPF-4R-6 — a11y, mikro UI, program kapanışı (4.7)

| # | İş | Doğrulama |
|---|-----|-----------|
| 6.1 | `verify-real-competitor-ux.mjs` v2: R5 shell maddeleri (omnibox, tablist, download shelf DOM) | node script |
| 6.2 | VoiceOver / axe: `SHELL_A11Y_MAC_CHECKLIST.md` | operatör |
| 6.3 | Overflow menü, toolbar yoğunluk, focus trap dialoglar | Playwright |
| 6.4 | `verify-shell-chrome-program-complete.mjs` + cpf4r* zinciri `cpf0-ship-lock-verify.sh` | CI |
| 6.5 | Soak: 3 gün günlük sürücü, regresyon tablosu | operatör imzası PR notu |

**%100 kapanış koşulu (hepsi AND):**

- Tüm `verify-cpf4r0` … `verify-cpf4r6` yeşil.
- Mac operatör checklist ≥ 95/100 (tanımlı rubrik).
- `COMPETITOR_UX_100_PHASED_PLAN.md` CPF-4 satırı reel %100 olarak işaretlenebilir.

---

## Operatör rubrik (reel % kalibrasyon)

Her alt alan 0–10; ağırlıklı ortalama = reel %. CI fazları geçince rubrik **minimum** +5 puan (otomatik %100 yok).

| Madde | 10 = Chrome günlük sürücü |
|-------|---------------------------|
| Omnibox | Öneri + güvenlik ikonları doğal |
| Sekmeler | Grup/pin/DnD sürtünmesiz |
| Persist | Yeniden başlatınca sekmeler/omnibox doğru |
| Çökme restore | Prompt + geri yükleme işe yarar |
| Ayarlar | Profil değiştirince state ayrılır |
| Çok pencere | İki pencere bağımsız odak/nav |
| a11y | VoiceOver ile sekme + omnibox gezinilebilir |

---

## Uygulama sırası ve paralellik

```mermaid
flowchart LR
  R0[CPF-4R-0 Mac daily]
  R1[CPF-4R-1 Omnibox]
  R2[CPF-4R-2 Tabs]
  R3[CPF-4R-3 Session]
  R4[CPF-4R-4 Settings]
  R5[CPF-4R-5 Multi-window]
  R6[CPF-4R-6 Sign-off]
  R0 --> R1
  R0 --> R2
  R0 --> R3
  R3 --> R4
  R4 --> R5
  R1 --> R6
  R2 --> R6
  R3 --> R6
  R5 --> R6
```

**CPF-8…12** ile çakışma yok (diğer boyutlar); shell fazları yalnızca `explorer-desktop` + `lertiva-shell` + smoke scriptleri.

**Mac operatör kapanışı (program):**

```bash
./scripts/mac-sync-main-for-vitrin.sh
bash scripts/cpf0-ship-lock-verify.sh
node scripts/verify-cpf4r0-shell-mac-daily.mjs   # 4R-0 sonrası
```

---

## COMPETITOR_UX tablosu güncelleme notu

CPF-4 satırı şu an **%58 → %100** ve yalnızca verify listesi. Reel ilerleme:

- **Kontrat tamamlandı** (~75 repo ölçeği): mevcut cpf4 merge.
- **Reel %100**: bu belgedeki **CPF-4R-0 … 4R-6** tamamı + operatör rubrik ≥95.

---

## Sonraki adım (agent)

1. `cursor/cpf4r-0-shell-mac-daily-7ba5` — 4R-0 smoke + checklist (kod).
2. `COMPETITOR_UX_100_PHASED_PLAN.md` CPF-4 bölümüne bu dosyaya link (tek paragraf).