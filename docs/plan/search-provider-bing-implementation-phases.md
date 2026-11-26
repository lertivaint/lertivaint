# Bing arama + gelir altyapısı — faz faz uygulama planı (izin sonrası gelir)

**Strateji:** Önce ürünü **izinsiz de çalışır** hale getir (Bing’e yönlendirme + ölçüm + mutabakat iskeleti). **Resmi gelir** yalnızca Microsoft anlaşması + gerçek `PC` kodu sonrası açılır (`LERTIVAINT_SEARCH_REVENUE_ENABLED=1`).

**İlişkili:** [ADR-470](../adr/470-search-provider-bing-pipeline.md), [rollout özeti](./search-provider-bing-rollout.md).

---

## Ön koşullar (tüm fazlar)

| # | Koşul | Durum |
|---|--------|--------|
| P0 | `data-chrome-visual-parity` günlük sürücü stabil | Devam eden |
| P1 | İmzalı/prod kanal ayrımı (`RELEASE_CHANNEL`) dokümante | E7 |
| P2 | Hukuk: KVKK arama bölümü taslağı (gelir iddiası olmadan) ✓ | `docs/legal/privacy-search-tr.md` (avukat onayı bekler) |
| P3 | Sahte `PC` üretmeme; test için `FORM=LERTIVAINT` / `*_NTP` | F1 ✓ |

---

## F1 — Resolver çekirdeği (izin gerekmez)

**Hedef:** Tüm arama URL’leri tek Rust modülünden; Bing/DDG/host ayrımı testli.

| ID | Görev | Dosya / çıktı | Kabul |
|----|--------|----------------|-------|
| F1.1 | `SearchEngine::Bing` + `build_search_url` | `search_provider.rs` | URL golden test |
| F1.2 | `resolve_omnibox_input` Bing/DDG dalı | `shell_settings.rs` | `s16_search_query_routes_to_bing` |
| F1.3 | `LERTIVAINT_BING_PC` + `LERTIVAINT_SEARCH_REVENUE_ENABLED` | `search_provider.rs` | env test |
| F1.4 | `record_search_dispatch` sayaç (sorgu yok) | `search_provider.rs` | unit test |
| F1.5 | Verify script | `verify-search-provider-bing-pipeline.mjs` | CI/local yeşil |
| F1.6 | Ayarlarda Bing seçeneği (sıra: önerilen ilk) | `index.html`, `*.ftl` | UI smoke |
| F1.7 | ~~NTP geçici Bing URL~~ → F2.2 kabuk çözümleyici | `ntp-start.js` | `verify-search-provider-surface-parity` |

**F1 bitti sayılır:** `node scripts/verify-search-provider-bing-pipeline.mjs` + omnibox Bing seçiliyken `bing.com/search` açılıyor.

**İzin:** Gerekmez.

---

## F2 — Tek yüzey + varsayılan motor (izin gerekmez)

**Hedef:** NTP, omnibox önerileri, ayarlar **aynı** motor; prod profilde varsayılan Bing; BETA’da DDG veya host kalabilir.

| ID | Görev | Teknik ayrıntı | Kabul |
|----|--------|----------------|-------|
| F2.1 | Tauri komutu `shell_resolve_omnibox_input` ✓ | `lib.rs` → `resolve_omnibox_input_surface` | invoke + unit |
| F2.2 | NTP `lertivaint-navigate-raw` → invoke ✓ | `ntp-start.js`, `main.js` | `verify-search-provider-surface-parity` |
| F2.3 | Omnibox zengin öneri arama satırları ✓ | `resolve_omnibox_suggestion_url` | unit + verify |
| F2.4 | Varsayılan `search_engine` politikası ✓ | `default_search_engine_for_release_channel` | stable→Bing, beta→DDG |
| F2.5 | First-run / profil migrate ✓ | Persist `search_engine` alanı; sadece yeni default | persist test |
| F2.6 | Host (`DefaultHost`) arama uyarısı ✓ | Gelişmiş (host) + uyarı satırı | i18n |
| F2.7 | Placeholder omnibox ✓ | `syncOmniboxPlaceholderFromSearchEngine` | i18n |
| F2.8 | `docs/DEPLOY.md` bölümü ✓ | env tablosu, secret isimleri | doküman review |
| F2.9 | Mac apply script env passthrough ✓ | `mac-explorer-daily-driver.env` | dokümente |

**F2 verify:** yeni `verify-search-provider-surface-parity.mjs` — NTP/Omnibox forbidden DDG string.

**İzin:** Gerekmez. **Hukuk F2-GATE:** gizlilik + ayarlar şeffaflık metni (gelir payı cümlesi “anlaşma sonrası aktif” şeklinde opsiyonel).

---

## F2b — Kanal ve gelir “kapısı” (izin öncesi simülasyon)

**Hedef:** Gelir sayımı **kapalı** çalışır; PC gelince tek env ile açılır.

| ID | Görev | Ayrıntı |
|----|--------|---------|
| F2b.1 | `SearchRevenueMode` enum: `Off`, `Staging`, `Live` ✓ | `evaluate_search_revenue_mode` |
| F2b.2 | UI ribbon BETA ✓ | `#chrome-overflow-search-revenue` |
| F2b.3 | Ayarlar arama durumu ✓ | `shell_search_provider_status` |
| F2b.4 | Sahte PC red ✓ | `verify-search-provider-no-fake-pc.mjs` |

**İzin:** Gerekmez. **Canlı gelir:** `Live` + gerçek PC **yasak** izin yokken.

---

## F3 — Telemetri ve mutabakat iskeleti (izin öncesi hazırlık)

**Hedef:** Microsoft dosyası geldiğinde karşılaştırabileceğiniz **kendi aggregate**’iniz.

| ID | Görev | Teknik | Gizlilik |
|----|--------|--------|----------|
| F3.1 | `SearchDispatchEvent` struct ✓ | `provider`, `surface`, `revenue_eligible`, `channel`, `region_iso`, `day_utc` | query yok |
| F3.2 | Günlük bucket dosyası ✓ | `~/.config/lertivaint/metrics/search-dispatch-YYYY-MM-DD.json` | lokal |
| F3.3 | Export CLI `lertiva-search-metrics export` ✓ | `crates/lertiva-shell` bin | — |
| F3.4 | CSV şema dokümanı ✓ | `docs/runbooks/bing-reconciliation.md` | — |
| F3.5 | Operatör diff script ✓ | `scripts/compare-bing-reconciliation.mjs` | fixture CSV |
| F3.6 | Rotasyon / max disk ✓ | 90 gün retention | `prune` |
| F3.7 | Threat model güncelleme ✓ | `docs/threat-models/search-dispatch-metrics.md` | — |

**F3 verify:** test fixture ile export + compare %0 sapma.

**İzin:** Mutabakat **doğrulaması** için Microsoft dosyası gerekir; **kod hazır** olabilir.

---

## F3b — Partner hazırlık paketi (paralel, iş geliştirme)

| ID | Çıktı | İçerik |
|----|--------|--------|
| B1 | 1 sayfa ürün özeti ✓ | `docs/partner/bing-product-one-pager.md` (MAU TBD) |
| B2 | Teknik exhibit taslağı ✓ | `docs/partner/bing-technical-exhibit-v1.md` |
| B3 | A-checklist CSV ✓ | `docs/partner/bing-application-checklist.csv` |
| B4 | Başvuru runbook ✓ | `docs/partner/bing-application-runbook.md` (gönderim insan) |
| B5 | Test PC şablonu ✓ | `docs/partner/bing-staging-pc-request.md` |

**Mühendislik bağımlılığı:** F2 + F3.1 minimum.

---

## F4 — İzin geldi: geliri açma (GATE: sözleşme + PC)

| ID | Görev | Kabul |
|----|--------|-------|
| F4.1 | GitHub Actions / deploy secret `LERTIVAINT_BING_PC` | prep ✓ `bing-github-actions-secrets.md`; değer **GATE** |
| F4.2 | `LERTIVAINT_SEARCH_REVENUE_ENABLED=1` stable kanal | ribbon “gelir: aktif” — UI ✓; env **GATE** |
| F4.3 | İlk 30 gün staging reconciliation haftalık | runbook ✓ `bing-revenue-go-live.md` |
| F4.4 | Hukuk: gelir payı cümlesi ayarlarda aktif | i18n ✓; **avukat onay** bekler |
| F4.5 | Fraud guard: kullanıcı başı günlük arama üst sınırı (opsiyonel) | ✓ `LERTIVAINT_SEARCH_DISPATCH_DAILY_CAP` |

**İzin:** **Zorunlu** canlı gelir için. Prep: `verify-search-provider-f4-prep.mjs`.

---

## F4 prep (sözleşme öncesi mühendislik) — ✓

Runbook, günlük cap env, canlı mod ayar metni; secret **değeri** yok.

---

## F5 — Ürün sertliği (izin öncesi/sonrası)

| ID | Görev | Kabul |
|----|--------|-------|
| F5.1 | E2E: motor değiştir → persist ✓ | `e2e/search-provider-bing.spec.mjs` |
| F5.2 | E2E: Bing NTP çözümü profil menüsü açıkken ✓ | mock `lertivaint-navigate-raw` |
| F5.3 | Regression: DefaultHost bilinçli URL only ✓ | `f53_default_host_*` unit |
| F5.4 | Intel / Mac daily driver rubric arama maddesi ✓ | `SHELL_DAILY_DRIVER_CHECKLIST.md` `search_provider` |
| F5.5 | Offline / hata: navigate hatası nav-error ✓ | F5 e2e mock |

---

## F6 — Coğrafya ve AB (izin + ürün GATE)

| ID | Görev |
|----|--------|
| F6.1 | `RegionPolicy`: TR, EU, US motor listesi ✓ | `search_region_policy.rs` |
| F6.2 | EU choice screen (DMA) ✓ | dialog + ayarlar ipucu + e2e; tam Chrome DMA polish opsiyonel |
| F6.3 | Varsayılan Bing yalnızca izin verilen ülkeler ✓ | `effective_default_search_engine` |

---

## F7 — Google ikinci tur (GATE: F4 + 90 gün temiz trafik)

Taslak ADR: [472](../adr/472-search-provider-google-second-round.md). Uygulama kodu **yok**; kapı listesi dokümante.

| ID | Görev | Durum |
|----|--------|--------|
| F7.0 | ADR + kapı listesi | ✓ taslak |
| F7.1+ | Google resolver / UI | GATE |

---

## Dosya haritası (kümülatif)

```text
crates/lertiva-shell/src/search_provider.rs     [F1–F3]
crates/lertiva-shell/src/search_dispatch_metrics.rs [F3]
crates/lertiva-shell/src/search_region_policy.rs   [F6]
crates/lertiva-shell/src/search_eu_choice.rs       [F6.2]
crates/lertiva-shell/src/bin/lertiva-search-metrics.rs [F3]
crates/lertiva-shell/src/shell_settings.rs      [F2 default policy]
apps/explorer-desktop/ui/ntp-start.js           [F2 invoke]
apps/explorer-desktop/ui/main.js                [F2 Tauri köprü]
apps/explorer-desktop/src-tauri/src/lib.rs      [F2 command]
docs/DEPLOY.md                                  [F2]
docs/runbooks/bing-reconciliation.md            [F3]
docs/partner/bing-*.md                          [F3b]
docs/legal/privacy-search-tr.md                 [F2-GATE hukuk]
scripts/verify-search-provider-*.mjs            [F2/F3]
scripts/verify-search-provider-program.mjs      [program kapısı]
e2e/search-provider-bing.spec.mjs               [F5]
```

---

## CI kapıları

| Faz | Komut |
|-----|--------|
| F1 | `verify-search-provider-bing-pipeline.mjs` |
| F2 | + `verify-search-provider-surface-parity.mjs` |
| F3 | + metrics export unit + reconciliation fixture |
| F4 | deploy checklist manuel |
| F5 | `verify-search-provider-f5.mjs` |
| F3b | `verify-search-provider-f3b.mjs` |
| F2-GATE | `verify-search-provider-f2-gate.mjs` |
| F6 | `verify-search-provider-f6.mjs` |
| F4 prep | `verify-search-provider-f4-prep.mjs` |
| Program (F1–F6 prep) | `verify-search-provider-program.mjs` (`npm run test` / CI) |

---

## Risk kaydı (izin öncesi çalışırken)

| Risk | Azaltma |
|------|---------|
| Kullanıcı gelir sanır | UI: “gelir kapalı” BETA |
| Sahte PC | lint + secret only |
| NTP/omnibox drift | F2 verify |
| Microsoft önce trafik görür, ödeme yok | beklenen; iletişim B3 |
| KVKK şikâyet | F2-GATE metin |

---

## Sıradaki uygulama sırası (mühendislik)

**İzin öncesi mühendislik:** F1–F6 + program kapısı ✓ (`npm run test`).

**Sırada (GATE):**

1. **F4** — partner PC + prod secret değerleri + hukuk onayı → `bing-revenue-go-live.md`
2. **F7** — F4 + 90 gün → ADR-472 uygulama
3. İsteğe bağlı: F6.2 görsel DMA parity (ayrı PR)

---

## Tanım: “Sorunsuz program” (izin öncesi hedef)

- [x] Kullanıcı her yüzeyden Bing/DDG seçebilir, persist eder  
- [x] Varsayılan stable = Bing, beta = DDG (veya bilinçli politika); AB = DDG + seçim  
- [x] Omnibox = NTP = öneri aynı URL  
- [x] Gelir modu kapalı; durum UI’da görünür (canlı şerit metni hazır, GATE)  
- [x] Günlük aggregate export çalışır (0 arama da geçerli)  
- [x] KVKK taslak metin yayında (taslak; hukuk onayı yok)  
- [x] Sahte partner ID yok (`verify-search-provider-no-fake-pc.mjs`)  

**Gelir çekildiği gün:** yalnızca F4 secret + hukuk onayı.

**Mühendislik signoff (izin öncesi):** [search-provider-pre-partner-signoff.md](../runbooks/search-provider-pre-partner-signoff.md)