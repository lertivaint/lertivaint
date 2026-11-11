# ADR-031: Fluent chrome i18n + WCAG baseline

## Durum

Kabul — Faz 5 spike.

## Bağlam

Explorer masaüstü kabuğu (`apps/explorer-desktop/ui`) önceden sabit Türkçe metin ve kısmi ARIA kullanıyordu. Faz 5 hedefi: **Fluent** kaynakları ve **WCAG 2.x** odaklı chrome erişilebilirliği.

## Karar

1. **Fluent `.ftl`** dosyaları: `ui/locales/tr.ftl`, `ui/locales/en.ftl` — tek kaynak; `ui/i18n.js` statik fetch + hafif FTL ayrıştırıcı (bundler yok).
2. **Locale**: `LERTIVAINT_LOCALE` → Tauri `ui_locale` komutu; `localStorage` `lertivaint.locale` ile geliştirici override.
3. **WCAG chrome**: skip link, görünür `:focus-visible`, gizli `<label>` + omnibox, `role="navigation"`, `aria-live` render şeridi, Arc graf düğümlerinde klavye (`Enter`/`Space`).
4. **CI**: `scripts/verify-i18n.mjs` — `tr`/`en` anahtar kümesi eşleşmesi.

## Sonuçlar

- Tam sayfa içeriği (iframe) ve teknik renderer şeridi henüz çevrilmedi (bilerek).
- Gelecek: `@fluent/bundle` + plural/select, RTL, sistem locale senkronu, otomatik axe/lighthouse gate.

## Referans

- [ACCESSIBILITY.md](../ACCESSIBILITY.md)
- [Mozilla Fluent](https://projectfluent.org/)
