# Uzantılar — rakip olgunluğu (C10)

Chrome Web Store **değil**; MV3 alt küme (`runtime`, `storage`, `tabs`) = ölçek C %100.

| API | Chrome karşılığı | Durum |
|-----|------------------|-------|
| `runtime` | yükleme olayı | ✓ |
| `storage.local` | persist | ✓ |
| `tabs` (read-only active) | sekme sorgu | ✓ |
| `runtime.sendMessage` (echo stub) | extension ↔ host | ✓ C+.10.1 |
| `tabs.sendMessage` + content script ping | tab ↔ content | ✓ C+.10.2 |
| policy-list sideload | enterprise | ✓ |

**Kapanış:** `verify-c10-extensions-competitor.mjs` + `c10_extensions_competitor_gate`
