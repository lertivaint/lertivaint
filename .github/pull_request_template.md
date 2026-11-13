## Özet

<!-- Ne değişti ve neden? -->

## Tür

- [ ] Özellik
- [ ] Hata düzeltmesi
- [ ] Altyapı / CI
- [ ] Dokümantasyon
- [ ] Arşiv / taşıma

## Kontrol listesi

- [ ] `npm run check` yerelde veya CI’da geçti

### Major release / güvenlik sınırı (B8 SDL)

Semver **major** (`vX.0.0`), IPC/sandbox/OSR sınırı veya `lertiva://` policy değişiyorsa:

- [ ] [threat-models/MAJOR_RELEASE_REVIEW.md](docs/threat-models/MAJOR_RELEASE_REVIEW.md) maddeleri dolduruldu veya PR açıklamasında referans verildi
- [ ] CodeQL + `dependency-audit` / `rust` içindeki `cargo audit` + `cargo deny` merge commit’te yeşil

- [ ] Modüler yapıya uygun paket/klasör kullanıldı
- [ ] Eski dosyalar silinmedi; gerekirse `archive/` altına taşındı
- [ ] Güvenlik/performans kuralları (sandbox, CORS, async IO) gözetildi

## Entegrasyon / Faz

İlgili faz: `docs/ROADMAP.md` — <!-- Faz 0–5 -->
