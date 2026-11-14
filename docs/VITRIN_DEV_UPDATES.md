# Vitrin dev sürümleri — indirme ve güncelleme (sade anlatım)

## Bugün ne var?

1. **Ön sayfa (lertivault.xyz)** — İndir tablosu `releases/manifest.json` dosyasından dolar. Her platform için dosya adı + SHA256 yazar.
2. **İmzasız Mac .dmg** — Apple notarize/imza yok; ilk açılışta **Sağ tık → Aç** (Gatekeeper). Bu normal dev kanalı davranışıdır.
3. **Linux** — Tek binary; çalıştırmak için terminalden `chmod +x` yeterli olabilir.

## Tek kaynak: vitrin (lertivault.xyz)

```text
Kod değişti → yeni build → releases/ + manifest.json → deploy → kullanıcı vitrin
```

GitHub Release şart değil. **Hangi dosyanın “güncel” olduğu** `manifest.json` + `SHA256SUMS` ile bellidir.

## Mac’e indirdim; sonra kodda değişiklik oldu — nasıl güncellerim?

### Şu anki pratik yol (dev kanalı)

| Durum | Ne yaparsınız |
|--------|----------------|
| Küçük geliştirmeler, sık iterasyon | Yeni build vitrine konunca **aynı sayfadan tekrar indirin**. Eski uygulamayı silip yenisini kurun (veya .dmg ile üzerine sürün). |
| Hangi sürümdeyim? | Dosya adındaki sürüm (`0.0.1`) veya manifest’teki `version` alanı. |
| Güncelleme var mı? | Vitrin `manifest.json` ve isteğe bağlı `releases/updater-dev.json` — sürüm numarası / tarih değiştiyse yeni build vardır. |

**Otomatik “Arka planda güncelle”** henüz varsayılan **kapalı**. Projede Tauri updater iskeleti var; üretimde GitHub Release + minisign imza beklenir. Dev vitrin için:

- `LERTIVAINT_UPDATER=1` deneysel; manifest **imzasız** olduğu için çoğu kurulumda **elle indirme** güvenilir yoldur.
- **Faz 5:** Uygulama açılışında `manifest.json` + `updater-dev.json` ile karşılaştırır; daha yüksek `vitrinProductVersion` / release sürümünde sarı banner + lertivault.xyz/#download linki.
- İleride: imza anahtarı + Tauri updater → tek tık güncelleme.

### Geliştirici ekibin yaptığı (sizin gördüğünüz sonuç)

1. Kod merge → sürüm aynı kalsa bile bazen yeniden build gerekir.
2. **Mac build host** veya agent: `./scripts/publish-vitrin-macos-unsigned.sh` (bkz. [VITRIN_MACOS_PIPELINE.md](VITRIN_MACOS_PIPELINE.md)).
3. `node scripts/stage-vitrin-macos-release.mjs …` + Linux stage → `manifest.json` güncellenir.
4. `deploy-lertivault-xyz.sh` → siteye yüklenir (deploy öncesi otomatik `render-vitrin-home`).
5. Siz ön sayfayı yenilersiniz; tabloda yeni dosya / yeni SHA256 görürsünüz.

### Ön sayfa otomatik (badge + durum metni)

`node scripts/render-vitrin-home.mjs` şunları tek seferde yapar:

- `releases/manifest.json` içine `product.vitrinHome` (TR/EN durum, badge, CEF bayrağı)
- `assets/data/vitrin-status.json` (statik yedek / hata durumunda)
- `index.html` içinde CSS/JS cache buster (`?v=<sürüm>`)

Ön sayfa JS, `manifest.json` yüklendiğinde badge ve `#vitrin-live-status` alanını günceller — elle HTML düzenlemek gerekmez.

Stage / publish / deploy hattında bu script zaten çağrılır; doğrulama: `node scripts/verify-vitrin-home-sync.mjs`.

**Kural:** Geliştirme hızlı giderken “bir kere indirdim, bir daha dokunmam” beklentisi yerine **“manifest değişti mi?”** bakmak veya arada **tekrar indirmek** dev kanalının parçasıdır.

### Geliştirici döngüsü (her güncelleme paketi)

1. **Sürüm** — Anlamlı kullanıcı güncellemesi için `apps/explorer-desktop/src-tauri/Cargo.toml` içindeki `version` artırın (`0.0.1` → `0.0.2`). Aynı sürümle yeniden build ederseniz yalnızca **SHA256** / `publishedAt` değişir.
2. **Mac** — `git pull` + `./scripts/publish-vitrin-macos-unsigned.sh` (manifest + `updater-dev.json` + deploy).
3. **Linux** — agent veya `stage-vitrin-linux-release.mjs` + deploy.
4. **Siz (Mac uygulaması)** — [lertivault.xyz/#download](https://lertivault.xyz/#download) → yeni sürüm veya yeni SHA256 → dmg indir → Uygulamalar’a sür (eskiyi silmek şart değil).

### Uygulama içi otomatik güncelleme (durum)

| Katman | Bugün | Sonra |
|--------|--------|--------|
| Vitrin manifest + indir sayfası | **Çalışıyor** | Aynı |
| `releases/updater-dev.json` | Mac publish sonrası üretilir (vitrin URL’leri) | UI’da “yeni sürüm var” |
| Tauri `check_for_update` | Kapalı; endpoint hâlâ GitHub + **minisign** ister | Vitrin + imzalı manifest |
| İmzasız `.dmg` | Otomatik kurulum yok — **elle dmg** normal | Notarize sonrası iyileşir |

Kurulu sürüm: uygulama **0.0.1** (pencere / About); vitrin: manifest’teki `version` + `sha256`.

## Mac .dmg üretimi (imzasız, bizim vitrin)

GitHub Actions zorunlu değil — [VITRIN_MACOS_PIPELINE.md](VITRIN_MACOS_PIPELINE.md).

```bash
./scripts/publish-vitrin-macos-unsigned.sh
```

Apple Silicon → `aarch64` dmg; Intel Mac ayrı build.

## İmzalı sürüme geçince (ileri)

Tag (`v0.1.0`) + Apple secret → notarize `.dmg`; updater GitHub’dan imzalı manifest çeker; uygulama içinden güncelleme daha sorunsuz olur. Bkz. [UPDATER.md](UPDATER.md), [SIGNED_RELEASE.md](SIGNED_RELEASE.md).