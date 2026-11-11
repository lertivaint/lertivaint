# Lertivaint Explorer — Yol Haritası

## Rakip referansları (analiz eksenleri)

| Ürün | Güçlü yön | Öğrenilecek risk |
|------|-----------|------------------|
| Firefox (Gecko) | XPCOM modülerliği, uzantı API, gizlilik | Eski mimari borcu |
| Chromium | Performans, DevTools, ekosistem | Bellek, tek vendor eğilimi |
| Safari (WebKit) | Enerji, platform entegrasyonu | Kapalı bileşenler |
| Ladybird | Sıfırdan, açık kaynak disiplini | Olgunluk |
| Servo | Paralel layout (Rust) | Üretim hazırlığı |

Detaylı notlar: `COMPETITIVE_ANALYSIS.md`.

---

## Faz 0 — DevEx ve GitHub (şu an)

- [x] LICENSE (MIT), README, `.gitignore`
- [x] `AGENTS.md` + `.cursor/rules/`
- [x] CI, Cursor PR auto-merge, `main` deploy iskeleti
- [x] Modüler klasör iskeleti + `archive/` politikası

## Faz 1 — Çekirdek sözleşmeler (4–8 hafta teknik kapsam)

- `packages/core`: süreç modeli, mesajlaşma, hata türleri
- `packages/network`: HTTP(S), DNS, önbellek arayüzü (mock → gerçek)
- `packages/renderer`: doküman yaşam döngüsü arayüzü (başlangıç: stub)
- Birim testleri + `npm run check` gerçek testlerle

## Faz 2 — Minimal tarayıcı kabuğu (MVP)

- Sekme + adres çubuğu + gezinme
- Tek renderer süreci, sandbox sınırları
- İlk duman testi (entegrasyon)

## Faz 3 — Üretim sertliği

- Güvenlik incelemesi, fuzz hedefleri (URL, HTML parser)
- Performans bütçeleri (TTI, bellek/sekme)
- Paket imzalama ve güncelleme kanalı

## Faz 4 — Lertiva ürün entegrasyonları

| Ürün | Entegrasyon |
|------|-------------|
| Lertiva Zip | Arşiv önizleme, doğrudan açma |
| Lertica Arc | Yer imi / graf önbellek paylaşımı |
| Lertiva Page | Sayfa düzenleyici ↔ gezgin köprüsü |

Adaptörler: `integrations/<ürün>/`.

## Faz 5 — Açık kaynak ve dağıtım

- Repo public (isteğe bağlı), imzalı release, çoklu platform CI matrisi
- Topluluk güvenlik politikası (`SECURITY.md`)
