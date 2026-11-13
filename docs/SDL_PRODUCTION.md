# SDL üretim (E8)

Security Development Lifecycle: CodeQL, bağımlılık denetimi, threat model ve bounty triyajı.

## CI kırılmazlık

| Kontrol | Workflow | Politika |
|---------|----------|----------|
| CodeQL (Rust + JS) | `.github/workflows/codeql.yml` | PR + `main` + haftalık schedule |
| `cargo audit` | `.github/workflows/rust.yml`, `dependency-audit.yml` | **Fail-closed** (advisory = kırmızı) |
| `cargo deny` | `.github/workflows/rust.yml`, `dependency-audit.yml` | `deny.toml` advisories/bans/sources |

Yerel:

```bash
node scripts/verify-e8-sdl.mjs
```

## Major release — threat model

Tag öncesi: [threat-models/MAJOR_RELEASE_REVIEW.md](threat-models/MAJOR_RELEASE_REVIEW.md) checklist’i doldurun; tarihi ortam değişkenine yazın:

```bash
export LERTIVAINT_THREAT_REVIEW_STAMP=2026-11-12
```

## Bounty triyaj SLA

Bkz. [BUG_BOUNTY.md](BUG_BOUNTY.md#triage-sla). Operatör onayı:

```bash
export LERTIVAINT_BOUNTY_SLA_ACK=1
```

## Strict release operatörü

Üretim SDL gate (Tauri `sdl_production_gate`):

```bash
export LERTIVAINT_CARGO_AUDIT_STRICT=1
export LERTIVAINT_CARGO_DENY_STRICT=1
export LERTIVAINT_THREAT_REVIEW_STAMP=YYYY-MM-DD
export LERTIVAINT_BOUNTY_SLA_ACK=1
```

`lertiva_core::sdl::evaluate_sdl_production_gate()` → `production_ready: true` yalnızca dört bayrak da set iken.
