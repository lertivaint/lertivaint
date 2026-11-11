# ADR-036: Render şeridi i18n

## Durum

Kabul — Fluent render/OSR teknik şeridi.

## Karar

Renderer durum satırı ve OSR ek açıklamaları `tr.ftl` / `en.ftl` anahtarlarına taşındı (`render-status-*`, `osr-caption-prime`).

## Dışarıda

iframe içeriği, log/console, backend hata metinleri.
