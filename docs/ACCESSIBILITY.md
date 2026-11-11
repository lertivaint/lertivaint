# Erişilebilirlik (Explorer chrome)

Hedef: **WCAG 2.1 AA** için kabuk (chrome); sayfa içeriği üçüncü taraf sitelerde kalır.

## Kapsam (Faz 5 spike)

| Alan | Uygulama |
|------|----------|
| Klavye | Skip link, sekme/omnibox/Gönder, Arc SVG düğümleri `tabindex=0` |
| Odak | `:focus-visible` ring (`styles.css`) |
| İsimlendirme | Fluent `data-i18n` → `aria-label` / `title` / metin |
| Canlı bölgeler | `#render-status` `role="status"` + `aria-live="polite"` |
| Kontrast | Koyu tema; vurgu `#a5b4fc` odak halkası |

## Locale

```bash
export LERTIVAINT_LOCALE=en   # veya tr (varsayılan)
```

Tarayıcıda `localStorage.setItem('lertivaint.locale','en')` ile override.

## Manuel kontrol listesi

1. Tab ile skip link → içerik çerçevesi.
2. Omnibox etiketi ekran okuyucuda duyulur (`visually-hidden` label).
3. Arc graf düğümü Enter ile arşiv URL’si açar.
4. `lang` on `<html>` locale ile uyumlu.

## Dışarıda kalan

- iframe içi sayfalar, DevTools, tam Fluent plural/rules (renderer şeridi çevrildi — ADR-036).
- Otomatik CI axe/Lighthouse (planlanan).
