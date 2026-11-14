# Vitrin dev sürümleri — indirme ve güncelleme (sade anlatım)

## Bugün ne var?

1. **Ön sayfa (lertivault.xyz)** — İndir tablosu `releases/manifest.json` dosyasından dolar. Her platform için dosya adı + SHA256 yazar.
2. **İmzasız Mac .dmg** — Apple notarize/imza yok; ilk açılışta **Sağ tık → Aç** (Gatekeeper). Bu normal dev kanalı davranışıdır.
3. **Linux** — Tek binary; çalıştırmak için terminalden `chmod +x` yeterli olabilir.

## Mac’e indirdim; sonra kodda değişiklik oldu — nasıl güncellerim?

### Şu anki pratik yol (dev kanalı)

| Durum | Ne yaparsınız |
|--------|----------------|
| Küçük geliştirmeler, sık iterasyon | Yeni build vitrine konunca **aynı sayfadan tekrar indirin**. Eski uygulamayı silip yenisini kurun (veya .dmg ile üzerine sürün). |
| Hangi sürümdeyim? | Dosya adındaki sürüm (`0.0.1`) veya manifest’teki `version` alanı. |
| Güncelleme var mı? | Vitrin `manifest.json` ve isteğe bağlı `releases/updater-dev.json` — sürüm numarası / tarih değiştiyse yeni build vardır. |

**Otomatik “Arka planda güncelle”** henüz varsayılan **kapalı**. Projede Tauri updater iskeleti var; üretimde GitHub Release + minisign imza beklenir. Dev vitrin için:

- `LERTIVAINT_UPDATER=1` deneysel; manifest **imzasız** olduğu için çoğu kurulumda **elle indirme** güvenilir yoldur.
- İleride: vitrin `updater-dev.json` + imza anahtarı → uygulama “Yeni sürüm var” diyebilir.

### Geliştirici ekibin yaptığı (sizin gördüğünüz sonuç)

1. Kod merge → sürüm aynı kalsa bile bazen yeniden build gerekir.
2. **Mac build host** veya agent: `./scripts/publish-vitrin-macos-unsigned.sh` (bkz. [VITRIN_MACOS_PIPELINE.md](VITRIN_MACOS_PIPELINE.md)).
3. `node scripts/stage-vitrin-macos-release.mjs …` + Linux stage → `manifest.json` güncellenir.
4. `deploy-lertivault-xyz.sh` → siteye yüklenir.
5. Siz ön sayfayı yenilersiniz; tabloda yeni dosya / yeni SHA256 görürsünüz.

**Kural:** Geliştirme hızlı giderken “bir kere indirdim, bir daha dokunmam” beklentisi yerine **“manifest değişti mi?”** bakmak veya arada **tekrar indirmek** dev kanalının parçasıdır.

## Mac .dmg üretimi (imzasız)

CI `vitrin-macos-unsigned` job’u veya **kendi Mac’inizde:**

```bash
bash scripts/package-macos-unsigned-dmg.sh
node scripts/stage-vitrin-macos-release.mjs dist/Lertivaint_Explorer_*_unsigned_*.dmg
./scripts/deploy-lertivault-xyz.sh   # sunucu SSH ile
```

Apple Silicon Mac’ten çıkan `.dmg` genelde `aarch64` içindir; Intel Mac için ayrı build gerekir.

## İmzalı sürüme geçince (ileri)

Tag (`v0.1.0`) + Apple secret → notarize `.dmg`; updater GitHub’dan imzalı manifest çeker; uygulama içinden güncelleme daha sorunsuz olur. Bkz. [UPDATER.md](UPDATER.md), [SIGNED_RELEASE.md](SIGNED_RELEASE.md).