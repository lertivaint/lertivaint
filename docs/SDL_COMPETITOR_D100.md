# SDL — rakip derinliği %100 (ölçek D, C8)

Security Development Lifecycle: `cargo audit` / `cargo deny`, threat review stamp, bounty SLA, CodeQL ve dependency audit CI.

| Alan | Durum | Kod |
|------|--------|-----|
| Audit strict | ✓ | `audit_strict_enabled` |
| Deny strict | ✓ | `deny_strict_enabled` |
| Threat review | ✓ | `threat_review_stamp` |
| Bounty SLA | ✓ | `bounty_sla_acknowledged` |
| CodeQL haftalık | ✓ | `.github/workflows/codeql.yml` |
| Dependency audit | ✓ | `dependency-audit.yml` |
| Derinlik kapısı | ✓ | `c8_sdl_depth_competitor_gate` |
| Explorer host | ✓ | `sdl_depth_host_status` |

```bash
node scripts/verify-c8-deepening-d100.mjs
```

**Ölçek C** (`verify-c8-sdl-competitor.mjs`) dar sözleşme; **D100** bu belge + derinleştirme scripti.
