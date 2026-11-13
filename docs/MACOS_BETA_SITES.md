# macOS beta — manuel gezinme URL’leri (Dβ4)

CEF fixture’ları ile örtüşen minimum set; kabuk beta kabulünde kullanılır.

| # | URL | Not |
|---|-----|-----|
| 1 | https://example.com | fixture |
| 2 | https://www.rust-lang.org | dokümantasyon |
| 3 | https://developer.mozilla.org | ağır DOM |
| 4 | https://github.com | SPA |
| 5 | https://en.wikipedia.org/wiki/Main_Page | uzun sayfa |
| 6 | https://www.w3.org | statik |
| 7 | https://releases.ubuntu.com | büyük liste |
| 8 | https://cursor.com | modern marketing |
| 9 | https://html5test.com | uyumluluk (bilinen kısıtlar OK) |
| 10 | https://browserbench.org | performans (opsiyonel) |

**Kabul:** 10 URL’den ≥8’i açılır; sekme değiştirme + yenile stabil.

Fixture kaynağı: `testdata/cef/production-smoke-urls.json` (genişletilebilir).
