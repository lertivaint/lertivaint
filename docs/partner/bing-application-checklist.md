# Bing partner başvuru A-checklist (B3)

Excel yerine sürüm kontrollü **CSV**: [bing-application-checklist.csv](./bing-application-checklist.csv).  
Google Sheets / Excel’e aktarın; `status` sütununu güncelleyin.

## Sütunlar

| Sütun | Açıklama |
|-------|----------|
| `id` | Madde kimliği (`A1` …) |
| `category` | Hukuk, teknik, iş, operasyon |
| `item` | Kontrol maddesi |
| `owner` | Rol |
| `status` | `pending` / `in_progress` / `done` / `n/a` |
| `evidence` | PR, dosya yolu veya ticket |
| `notes` | Serbest not |

## Başvuru öncesi minimum yeşil

- A1–A4 hukuk + gizlilik taslağı (F2-GATE)
- B1–B5 teknik exhibit + verify scriptleri
- C1 ürün one-pager onayı
- D1 başvuru runbook okundu
- E1 test PC talebi gönderildi (B5 şablonu)

Doğrulama (mühendislik paketi):

```bash
node scripts/verify-search-provider-f3b.mjs
```

**B4 gönderim** ve **B5 canlı PC** bu checklist’te `pending` kalır; mühendislik yalnızca şablon sağlar.