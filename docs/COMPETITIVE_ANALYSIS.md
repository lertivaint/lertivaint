# Rakip Analizi (taslak)

Bu belge fazlar ilerledikçe doldurulacaktır. Her madde için: **özellik**, **bizim pozisyon**, **kaynak**.

## Firefox

- **Motor**: Gecko + SpiderMonkey
- **Güç**: Gizlilik özellikleri, containers, mature extension model
- **Risk**: Legacy API yüzeyi
- **Bizim hedef**: Daha küçük, modüler çekirdek; Lertiva ürün ailesiyle doğal entegrasyon

## Chromium

- **Motor**: Blink + V8, çok süreçli
- **Güç**: Performans, DevTools, PWA
- **Risk**: Kaynak kullanımı, güncelleme sıklığı baskısı

## WebKit / Safari

- **Güç**: Mobil enerji optimizasyonu
- **Kısıt**: Platforma özel katmanlar

## Ladybird / Servo (açık kaynak yeni nesil)

- **Güç**: Modern kod tabanı, topluluk momentumu
- **Risk**: Eksik web uyumluluğu

## Sonraki adımlar (ajan görevi)

1. Her motor için süreç modeli diyagramı ekle
2. Lertivaint için **non-goal** listesi (ör. mobil ilk sürüm yok)
3. Lisans uyumluluğu matrisi (MIT çekirdek + üçüncü parti)
