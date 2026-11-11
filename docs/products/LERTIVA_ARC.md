# Lertiva Arc (Explorer entegrasyonu)

Ürün: [Lertiva Arc — WinLRT](https://winlrt.com.tr/urunler/lertiva-arc/)

## Explorer’da

- Omnibox: `lertiva://arc/graph`
- Önizleme JSON: `product_id: lertiva-arc`, `archive_formats: 7z/rar/zip`, graf düğümleri ve kenarlar.
- Masaüstü: Arc paneli (SVG graf + arşiv kısayolları → `lertiva://zip/preview/...`).

## Veri

`testdata/integrations/arc/graph.json` — örnek düğümler (`releases.7z`, `backup.rar`, …).

HTTP mock: `GET /v1/graph?route=graph` (`docs/PRODUCTION_SERVICES.md`).
