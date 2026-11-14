# Ön görünüm + ürün — rakip seviyesi (faz planı)

**Kapsam:** (1) **lertivault.xyz** vitrin, (2) **Explorer** kabuk + sayfa alanı, (3) **dağıtım/güncelleme**.  
**Referans:** Chrome / Firefox / Arc günlük sürücü; teknik kapılar: [COMPETITOR_PARITY_100.md](COMPETITOR_PARITY_100.md), [SHELL_COMPETITOR_PARITY.md](SHELL_COMPETITOR_PARITY.md).

**Bugün:** Gerçek rakip master plan: [REAL_COMPETITOR_MASTER_WAVES.md](REAL_COMPETITOR_MASTER_WAVES.md) (R1–R10). Premium Faz 0–6 vitrin/kabuk metadata; **ürün parity** R3+ (CEF). Dalga R1–R2 = 0.0.9 (yeni sekme dashboard, entegrasyon çekmecesi).

---

## Faz 0 — Temel vitrin (tamamlandı)

| Yapılan | Kanıt |
|---------|--------|
| Mac/Linux vitrin indirme | `verify-live-vitrin-releases.mjs` |
| Big Sur’dan publish (worker yok) | [MAC_BIGSUR_VITRIN.md](MAC_BIGSUR_VITRIN.md) |
| Dev güncelleme modeli | [VITRIN_DEV_UPDATES.md](VITRIN_DEV_UPDATES.md) |
| Premium shell v2 CSS | `product-premium.css`, `data-product-shell=premium-v2` |

**Sizin taraf:** Fazlar tamamlanana kadar ara kurulum yok; en sonda tek `git pull` + `publish-vitrin-macos-unsigned.sh` (veya vitrinden hazır dmg).

---

## Faz 1 — Görünüm ve ilk izlenim (rakip “landing + chrome”)

**Hedef:** Vitrin ve uygulama açılışı, Arc/Chrome kalitesinde *görsel* ve *boş ekran yok*.

| # | İş | Çıktı | Agent / siz |
|---|-----|--------|-------------|
| 1.1 | **Beyaz içerik kutusu** — vitrin iframe’de açılmıyorsa (`X-Frame-Options`) | Varsayılan URL: yerel `start.html` veya vitrin için `frame-ancestors` | Kod + nginx |
| 1.2 | **Vitrin UI wave 2** — hero, indir kartları (tablo + kart grid), TR/EN tipografi, ekran görüntüsü | `lertivault.xyz` tam sayfa mock | UI/CSS |
| 1.3 | **Kabuk layout wave 2** — tek satır omnibox, sekme çubuğu üstte, ikon seti (emoji → SVG) | `product-premium.css` + html | UI |
| 1.4 | **Yerel yeni sekme** — hızlı bağlantılar, sürüm, vitrin linki | `start.html` zenginleştirme | UI |
| 1.5 | **Sürüm şeridi canlı** — Cargo.toml → UI (hardcoded `v0.0.3` kalkar) | `updater_config` / build stamp | Rust + JS |

**Kapanış:** Ekran kaydı: açılışta premium start, vitrinde hero + 0.0.x dmg; `node scripts/verify-live-vitrin-releases.mjs`.

**Süre / risk:** Düşük–orta; çoğu statik UI. 1.1 kullanıcıyı doğrudan etkiler.

---

## Faz 2 — Günlük sürücü kabuk (rakip C2)

**Hedef:** [SHELL_COMPETITOR_PARITY.md](SHELL_COMPETITOR_PARITY.md) maddelerinin *hissedilen* kalitesi (sadece yeşil test değil).

| # | İş | Rakip karşılığı |
|---|-----|-----------------|
| 2.1 | Sekme UX — sürükle-bırak, grup renkleri, pin görünümü | Chrome sekmeler |
| 2.2 | Omnibox — öneri, güvenli/kilit ikonları, URL highlight | Chrome omnibox |
| 2.3 | Yer imi çubuğu — klasörler, DnD, boş durum | Firefox bookmarks bar |
| 2.4 | İndirme rafı — ilerleme, açılış, iptal | Chrome download shelf |
| 2.5 | Klavye kısayolları turu + ayarlar paneli okunaklı | Firefox + Chrome |
| 2.6 | Performans — açılış süresi, sekme değiştirme hissi | Lighthouse / manuel |

**Kapanış:** `verify-c2-shell-competitor.mjs`, `verify-b2-shell-e2e.mjs`, tur snapshot yeşil.

---

## Faz 3 — Motor ve gerçek web (CEF / C3–C5)

**Hedef:** `example.com` / boş kutu yerine gerçek site render; rakip “motor” boyutu.

| # | İş | Not |
|---|-----|-----|
| 3.1 | macOS `third_party/cef` + `stage-macos-cef-for-bundle` gerçek framework | Intel Big Sur build host |
| 3.2 | OSR/GPU yolu üretim profili | [COMPETITOR_PARITY_100.md](COMPETITOR_PARITY_100.md) C5 |
| 3.3 | Web uyumluluk matrisi smoke | C9 verify |
| 3.4 | Güvenlik — sandbox roadmap görünür kullanıcı metni | C4 |

**Kapanış:** Karmaşık siteler (haber, SPA) Explorer içinde; C3 verify yeşil.

---

## Faz 4 — Özellik seti (uzantı, DevTools, sync)

**Hedef:** Sol menüdeki **Uzantılar / DevTools / PWA / Mobil** boş kabuk değil, sınırlı ama çalışır MVP.

| Boyut | Faz | Doc |
|-------|-----|-----|
| Uzantılar | C10 | [EXTENSIONS_COMPETITOR_PARITY.md](EXTENSIONS_COMPETITOR_PARITY.md) |
| DevTools | C11 | [DEVTOOLS_COMPETITOR_PARITY.md](DEVTOOLS_COMPETITOR_PARITY.md) |
| Sync / PWA | C13 | [SYNC_PWA_PRODUCTION.md](SYNC_PWA_PRODUCTION.md) |

Her biri: panel UI + 1–2 kullanıcı akışı + verify script.

---

## Faz 5 — Dağıtım ve güncelleme (rakip “auto-update”)

**Hedef:** Siz yalnızca vitrinden; mümkünse uygulama içi bildirim.

| # | İş |
|---|-----|
| 5.1 | Her merge → sürüm bump + Mac/Linux publish otomasyonu (agent veya Mac script) |
| 5.2 | Vitrin `updater-dev.json` + uygulama “yeni sürüm var” (manifest karşılaştırma) |
| 5.3 | minisign + imzalı dmg (Gatekeeper) | [SIGNED_RELEASE.md](SIGNED_RELEASE.md) |
| 5.4 | Tauri updater endpoint → `lertivault.xyz` (GitHub değil) |

**Kapanış:** İki ardışık sürümde vitrin uyarısı veya tek tık güncelleme yolu dokümante.

---

## Faz 6 — Üretim vitrin ve marka

| # | İş |
|---|-----|
| 6.1 | Çoklu dil vitrin (TR/EN tam), SEO, OG görselleri (gerçek screenshot) |
| 6.2 | Sürüm notları sayfası (`/releases/notes.html` veya manifest `notes`) |
| 6.3 | Durum sayfası / SLA metni (isteğe bağlı) |

---

## Öncelik sırası (öneri)

```text
Faz 1 (beyaz ekran + vitrin wave 2 + kabuk layout)  → hemen
Faz 2 (günlük sürücü hissi)                         → paralel başlayabilir
Faz 5.1 (sizin işiniz: publish döngüsü)              → her PR sonrası
Faz 3 (CEF)                                          → motor için zorunlu
Faz 4–6                                              → özellik ve marka
```

---

## Rol paylaşımı

| Kim | Ne |
|-----|-----|
| **Siz** | Vitrinden dmg kurmak; vitrin/v0.x doğrulamak |
| **Mac (Big Sur)** | `publish-vitrin-macos-unsigned.sh` |
| **Agent** | Faz 1–6 kod, vitrin deploy (dikkat: rsync dmg’yi silmesin — önce publish, sonra static deploy veya manifest-only deploy ayrımı) |
| **Worker (ileride)** | macOS 13.5+ otomatik publish |

---

## İlişkili komutlar

```bash
node scripts/verify-live-vitrin-releases.mjs
node scripts/verify-competitor-parity-100.mjs
./scripts/publish-vitrin-macos-unsigned.sh   # Mac
```

**Güncel sürüm satırı:** `apps/explorer-desktop/src-tauri/Cargo.toml` → vitrin dmg adı ve `Premium · vX` şeridi.