# Technical exhibit — Bing search integration (B2)

**Product:** Lertivaint Explorer  
**Contract:** `search-provider-bing-pipeline-v1`  
**Implementation:** `crates/lertiva-shell/src/search_provider.rs`

## Search entry surfaces

| Surface | UI origin | `SearchDispatchSurface` | Notes |
|---------|-----------|---------------------------|--------|
| Omnibox | Address bar submit | `omnibox` | Primary navigation |
| New tab | NTP search box | `new_tab` | `FORM=LERTIVAINT_NTP` when no `PC` |
| Suggestions | Omnibox dropdown pick | `suggestion` | Preview URL only; dispatch not inflated while typing |

All surfaces call the same resolver: `resolve_omnibox_input` / `shell_resolve_omnibox_input` (Tauri).

## Bing URL template

**Base:**

```text
https://www.bing.com/search?q={query}
```

**Query encoding:** space → `+`; other non-unreserved bytes → `%XX` (custom encoder, RFC 3986 subset).

### Partner attribution (`PC`)

When `LERTIVAINT_BING_PC` is set in the release environment:

```text
https://www.bing.com/search?q={query}&PC={partner_code}
```

- `partner_code` is percent-encoded as a single token.
- **No** `PC` value is stored in git; CI/deploy secret only.

### Pre-partner / staging (`FORM`)

When `LERTIVAINT_BING_PC` is **not** set:

| Surface | Appended parameter |
|---------|-------------------|
| Omnibox, suggestion | `&FORM=LERTIVAINT` |
| New tab | `&FORM=LERTIVAINT_NTP` |

Revenue is **not** counted in this mode (`SearchRevenueMode::Off` or `Staging`).

## Release channels

| Channel | Default engine | Revenue default |
|---------|----------------|-----------------|
| `stable` | Bing | Off until F4 secrets |
| `beta` | DuckDuckGo | Off (`LERTIVAINT_SEARCH_REVENUE_ENABLED=0` recommended) |

Channel source: `lertiva_core::distribution::release_channel()`.

## Environment variables

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_BING_PC` | Partner `PC=` value (production) |
| `LERTIVAINT_SEARCH_REVENUE_ENABLED` | `1` enables revenue path when `PC` present |
| `LERTIVAINT_SEARCH_METRICS` | `1` disables local dispatch aggregates |
| `LERTIVAINT_REGION_ISO` | ISO-3166 alpha-2 for metrics + default engine policy (default `XX` → ROW) |

Documented in [DEPLOY.md](../DEPLOY.md).

## Telemetry (reconciliation v1)

- **Stored:** daily counts by `provider`, `surface`, `revenue_eligible`, `channel`, `region_iso`
- **Not stored:** query text, user id, tab id
- Export: `lertiva-search-metrics export`
- Operator diff: `scripts/compare-bing-reconciliation.mjs`

Contract: `search-dispatch-metrics-v1`.

## User choice / alternates

Settings → Search engine:

- `bing` — Bing (recommended on stable)
- `duck_duck_go` — DuckDuckGo
- `default_host` — Advanced: host-as-navigation only (no search URL for plain queries)

## Verification (engineering)

```bash
node scripts/verify-search-provider-bing-pipeline.mjs
node scripts/verify-search-provider-surface-parity.mjs
node scripts/verify-search-provider-metrics.mjs
```