# Lertivaint — Agent Playbook

Bu dosya, Cursor / Cloud Agent ve diğer otomasyonların **her oturumda** okuması gereken üst düzey kuralları özetler. Ayrıntılar `.cursor/rules/` altındadır.

## Ürün vizyonu

**Lertivaint Explorer**: global ölçekte, Firefox benzeri, modüler bir tarayıcı. İlk hedef sağlam çekirdek; sonrasında **Lertiva Zip**, **Lertica Arc**, **Lertiva Page** ile entegrasyon (`integrations/`).

## Depo düzeni (zorunlu)

| Yol | Amaç |
|-----|------|
| `packages/` | Aktif, modüler kod (core, network, renderer, shell, …) |
| `integrations/` | Harici Lertiva ürünleri için adaptörler (ileride) |
| `archive/` | Kullanımdan kalkan dosyalar — **silme**, taşı + README notu |
| `docs/` | Yol haritası, mimari, rakip analizi |
| `scripts/` | CI ile uyumlu build/test/lint girişleri |
| `.github/` | CI, otomatik merge, deploy |

Yeni özellik: mümkünse **yeni paket** veya alt modül; devasa tek dosyadan kaçın.

## GitHub otomasyonu (ajanın yapması gerekenler)

1. Çalışmayı `cursor/<açıklayıcı-isim>-7ba5` dalında yap.
2. Değişiklikleri commit + `git push -u origin <branch>`.
3. PR aç / güncelle; **merge kullanıcıya bırakılmaz** — CI yeşil olunca `auto-merge-cursor` devreye girer.
4. `main` birleşince **Deploy** workflow production ortamına işaret eder (şimdilik doğrulama + artifact; hosting secret’ları sonra eklenir).

## Mühendislik ilkeleri (özet)

- Önce düşün, varsayımları yaz; belirsiz kritik tasarımda (rendering, networking) kullanıcıya sor.
- Basitlik: gereksiz abstraction ve “ileride lazım olur” kodu yok.
- Cerrahi diff: sadece istenen davranış; çalışan kodu keyfi refactor etme.
- Güvenlik: sandbox, site izolasyonu, CORS; ham HTML enjeksiyonu yok.
- Performans: main thread’i bloke etme; ağ IO asenkron.
- Test: mümkünse **önce kırmızı test**, sonra yeşile çeviren kod.

## Belgeler

- Faz planı: `docs/ROADMAP.md`
- Mimari: `docs/ARCHITECTURE.md`
- Rakipler: `docs/COMPETITIVE_ANALYSIS.md`

## Arşiv kuralı

Dosya “eski” ise: `archive/YYYY-MM-DD/<eski-yol>/` altına taşı, yerine kısa bir `README.md` veya yönlendirme bırak; git geçmişi korunur.
