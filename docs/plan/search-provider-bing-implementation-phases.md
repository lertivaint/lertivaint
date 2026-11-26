# Bing arama + gelir altyapısı — faz faz uygulama planı (izin sonrası gelir)

**Strateji:** Önce ürünü **izinsiz de çalışır** hale getir (Bing’e yönlendirme + ölçüm + mutabakat iskeleti). **Resmi gelir** yalnızca Microsoft anlaşması + gerçek `PC` kodu sonrası açılır (`LERTIVAINT_SEARCH_REVENUE_ENABLED=1`).

**İlişkili:** [ADR-470](../adr/470-search-provider-bing-pipeline.md), [rollout özeti](./search-provider-bing-rollout.md).

---

## Ön koşullar (tüm fazlar)

| # | Koşul | Durum |
|---|--------|--------|
| P0 | `data-chrome-visual-parity` günlük sürücü stabil | Devam eden |
| P1 | İmzalı/prod kanal ayrımı (`RELEASE_CHANNEL`) dokümante | E7 |
| P2 | Hukuk: KVKK arama bölümü taslağı (gelir iddiası olmadan) | F2-GATE |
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
| F2.3 | Omnibox zengin öneri arama satırları | `cpf4_omnibox_advanced.rs`, `shell-chrome.js` | aynı URL |
| F2.4 | Varsayılan `search_engine` politikası | `ShellSettings::default()` veya first-run | `RELEASE_CHANNEL=stable` → Bing; `beta` → DDG |
| F2.5 | First-run / profil migrate | Yeni profil Bing; eski DDG korunur | persist test |
| F2.6 | Host (`DefaultHost`) arama uyarısı | Ayarlarda “gelişmiş”, arama için önerilmez | copy review |
| F2.7 | Placeholder omnibox | `omnibox-placeholder` Bing metni (Google metni kaldır) | i18n |
| F2.8 | `docs/DEPLOY.md` bölümü | env tablosu, secret isimleri | doküman review |
| F2.9 | Mac apply script env passthrough | `mac-explorer-apply-local-build.sh` opsiyonel `.env` | dokümente |

**F2 verify:** yeni `verify-search-provider-surface-parity.mjs` — NTP/Omnibox forbidden DDG string.

**İzin:** Gerekmez. **Hukuk F2-GATE:** gizlilik + ayarlar şeffaflık metni (gelir payı cümlesi “anlaşma sonrası aktif” şeklinde opsiyonel).

---

## F2b — Kanal ve gelir “kapısı” (izin öncesi simülasyon)

**Hedef:** Gelir sayımı **kapalı** çalışır; PC gelince tek env ile açılır.

| ID | Görev | Ayrıntı |
|----|--------|---------|
| F2b.1 | `SearchRevenueMode` enum: `Off`, `Staging`, `Live` | Off = sayaç işaretsiz; Staging = sayaç + `PC` yok uyarı log |
| F2b.2 | UI ribbon BETA: “Arama geliri: kapalı (partner onayı bekleniyor)” | `chrome-overflow-product-ribbon` veya about |
| F2b.3 | `about:settings` / program panel arama durumu | provider, revenue_mode, pc_configured: bool |
| F2b.4 | Sahte PC red | CI lint: `PC=[A-Z0-9]{6}` pattern in repo yasak |

**İzin:** Gerekmez. **Canlı gelir:** `Live` + gerçek PC **yasak** izin yokken.

---

## F3 — Telemetri ve mutabakat iskeleti (izin öncesi hazırlık)

**Hedef:** Microsoft dosyası geldiğinde karşılaştırabileceğiniz **kendi aggregate**’iniz.

| ID | Görev | Teknik | Gizlilik |
|----|--------|--------|----------|
| F3.1 | `SearchDispatchEvent` struct | `provider`, `surface`, `revenue_eligible`, `channel`, `region_iso`, `day_utc` | query yok |
| F3.2 | Günlük bucket dosyası | `~/.config/lertivaint/metrics/search-dispatch-YYYY-MM-DD.json` | lokal |
| F3.3 | Export CLI `lertiva-search-metrics export` | `crates/lertiva-shell` veya küçük bin | — |
| F3.4 | CSV şema dokümanı | `docs/runbooks/bing-reconciliation.md` | — |
| F3.5 | Operatör diff script | `scripts/compare-bing-reconciliation.mjs` | fixture CSV |
| F3.6 | Rotasyon / max disk | 90 gün retention | ADR notu |
| F3.7 | Threat model güncelleme | `docs/threat-models/` arama telemetrisi | — |

**F3 verify:** test fixture ile export + compare %0 sapma.

**İzin:** Mutabakat **doğrulaması** için Microsoft dosyası gerekir; **kod hazır** olabilir.

---

## F3b — Partner hazırlık paketi (paralel, iş geliştirme)

| ID | Çıktı | İçerik |
|----|--------|--------|
| B1 | 1 sayfa ürün özeti | MAU tahmini, macOS, TR+, varsayılan Bing |
| B2 | Teknik exhibit taslağı | URL şablonu, parametreler, kanal listesi |
| B3 | A-checklist dolu Excel | ADR dışı iş dosyası |
| B4 | Başvuru gönderimi | Microsoft/Yahoo kanal |
| B5 | Test PC isteği | staging ortamı |

**Mühendislik bağımlılığı:** F2 + F3.1 minimum.

---

## F4 — İzin geldi: geliri açma (GATE: sözleşme + PC)

| ID | Görev | Kabul |
|----|--------|-------|
| F4.1 | GitHub Actions / deploy secret `LERTIVAINT_BING_PC` | prod only |
| F4.2 | `LERTIVAINT_SEARCH_REVENUE_ENABLED=1` stable kanal | ribbon “gelir: aktif” |
| F4.3 | İlk 30 gün staging reconciliation haftalık | runbook |
| F4.4 | Hukuk: gelir payı cümlesi ayarlarda aktif | avukat onay |
| F4.5 | Fraud guard: kullanıcı başı günlük arama üst sınırı (opsiyonel) | config |

**İzin:** **Zorunlu** bu fazda.

---

## F5 — Ürün sertliği (izin öncesi/sonrası)

| ID | Görev | Kabul |
|----|--------|-------|
| F5.1 | E2E: motor değiştir → persist | Playwright |
| F5.2 | E2E: Bing toggle profil menüsü açıkken arama | — |
| F5.3 | Regression: DefaultHost bilinçli URL only | unit |
| F5.4 | Intel / Mac daily driver rubric arama maddesi | cpf runbook |
| F5.5 | Offline / hata: Bing açılamazsa kullanıcı mesajı | shell error UX |

---

## F6 — Coğrafya ve AB (izin + ürün GATE)

| ID | Görev |
|----|--------|
| F6.1 | `RegionPolicy`: TR, EU, US motor listesi |
| F6.2 | EU choice screen (DMA) — ayrı ADR |
| F6.3 | Varsayılan Bing yalnızca izin verilen ülkeler |

---

## F7 — Google ikinci tur (GATE: F4 + 90 gün temiz trafik)

ADR-470 F4 ile aynı; ayrı sözleşme ADR.

---

## Dosya haritası (kümülatif)

```text
crates/lertiva-shell/src/search_provider.rs     [F1–F3]
crates/lertiva-shell/src/search_metrics.rs      [F3 yeni crate modül]
crates/lertiva-shell/src/shell_settings.rs      [F2 default policy]
apps/explorer-desktop/ui/ntp-start.js           [F2 invoke]
apps/explorer-desktop/ui/main.js                [F2 Tauri köprü]
apps/explorer-desktop/src-tauri/src/lib.rs      [F2 command]
docs/DEPLOY.md                                  [F2]
docs/runbooks/bing-reconciliation.md            [F3]
docs/legal/privacy-search-tr.md                 [F2-GATE hukuk]
scripts/verify-search-provider-*.mjs            [F2/F3]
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
| F5 | Playwright search-provider suite |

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

1. **F2.1–F2.3** (NTP + invoke + öneri parity) — en yüksek kullanıcı etkisi  
2. **F2.4–F2.5** (varsayılan Bing stable)  
3. **F2b** (revenue mode kapısı)  
4. **F3.1–F3.3** (persist metrics)  
5. **F5** e2e  
6. **F3b** paralel iş geliştirme  
7. **F4** izin gelince  

Her alt faz = ayrı `cursor/bing-search-f2-1-...-7ba5` PR, `npm run check` yeşil.

---

## Tanım: “Sorunsuz program” (izin öncesi hedef)

- [ ] Kullanıcı her yüzeyden Bing/DDG seçebilir, persist eder  
- [ ] Varsayılan stable = Bing, beta = DDG (veya bilinçli politika)  
- [ ] Omnibox = NTP = öneri aynı URL  
- [ ] Gelir modu kapalı; durum UI’da görünür  
- [ ] Günlük aggregate export çalışır (0 arama da geçerli)  
- [ ] KVKK taslak metin yayında  
- [ ] Sahte partner ID yok  

**Gelir çekildiği gün:** yalnızca F4 secret + hukuk onayı.