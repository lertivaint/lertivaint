# Test / staging Bing `PC` kodu talebi (B5)

**Amaç:** Partner onayı öncesi sayılan arama davranışını staging ortamda doğrulamak.  
Production geliri **açılmaz** (F4 GATE).

## Talep özeti (e-posta gövdesi şablonu)

Konu: `Lertivaint Explorer — staging PC code request (FORM=LERTIVAINT)`

```text
Hello,

We are preparing a desktop browser distribution (Lertivaint Explorer, macOS first)
with Microsoft Bing as the default search engine on the stable channel.

Staging / test attribution (no production revenue yet):
  - Omnibox: https://www.bing.com/search?q={query}&FORM=LERTIVAINT
  - New tab:  https://www.bing.com/search?q={query}&FORM=LERTIVAINT_NTP
  - When PC is provisioned: ...&PC={assigned_staging_code}

Surfaces: omnibox, new tab page, suggestion selection (same resolver).
Query text is not persisted in our metrics; daily aggregates only.

Attachments: technical exhibit (bing-technical-exhibit-v1.md), product one-pager.

Please advise staging PC assignment and any QA steps you require.

Regards,
[Name / Company — TBD]
```

## Ortam ayrımı

| Ortam | `LERTIVAINT_BING_PC` | `LERTIVAINT_SEARCH_REVENUE_ENABLED` | Beklenen mod |
|-------|----------------------|-------------------------------------|--------------|
| Geliştirme | yok | yok / `0` | Off + `FORM=` |
| Staging (PC verildi) | staging secret | `1` | Live (staging PC) |
| Production | prod secret | `1` | Live — **yalnızca F4** |

## Mühendislik kabul

Staging secret yalnızca deploy hedefinde; repoda veya fixture’ta **gerçek veya sahte PC string’i yok** (`verify-search-provider-no-fake-pc.mjs`).

Checklist: `E1` iş geliştirme `done` yapılır; `E2` F4 ile birlikte.