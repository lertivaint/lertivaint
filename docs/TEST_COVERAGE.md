# Test ve kalite hedefleri (E1)

Program **%100 — E1 Rust çekirdek** ile uyumlu workspace barları.

## Zorunlu yeşil

| Kapı | Komut | CI |
|------|--------|-----|
| Format | `cargo fmt --all -- --check` | `rust.yml` |
| Clippy deny | `cargo clippy … -D warnings` | `rust.yml`, `npm run check` |
| Workspace test | `cargo test --workspace --exclude explorer-desktop` | `rust.yml`, `npm run test` |
| Policy entegrasyon | `cargo test -p lertiva-net --test policy_integration` | `verify-e1-core-hardening.mjs` |
| Fuzz smoke | `bash scripts/run-fuzz-smoke.sh` | `rust.yml` job `fuzz-smoke` |
| Perf budget | `node scripts/check-perf-budget.mjs` | `rust.yml` |

## Kapsam hedefi (çekirdek crate’ler)

| Crate | Hedef | Not |
|-------|-------|-----|
| `lertiva-core` | IPC + process model kritik yollar testli | `ipc_codec`, `ping_pong` |
| `lertiva-policy` | Mixed content + CSP stub unit + integration | `cargo test -p lertiva-policy --tests` |
| `lertiva-net` | URL parse + redirect zinciri | fuzz + unit |

## B1 — ölçülen coverage (ürün)

| Crate | Min satır % | Komut | CI |
|-------|-------------|--------|-----|
| `lertiva-policy` | **≥ 90** (`policy.rs`; `lib.rs` hariç) | `bash scripts/run-coverage-smoke.sh` | `rust.yml` job `coverage-smoke` |
| C1 ölçek | `lertiva-net` ≥85 + core gate testleri | `node scripts/run-coverage-smoke-c1.mjs` | `verify-c1-core-competitor.mjs` |

Ortam: `cargo-llvm-cov`; eşik `B1_MIN_LINE_COVER` (varsayılan 90).

Diğer çekirdek crate’ler için satır yüzdesi sırayla B1.x alt PR’larında genişletilir.

## Explorer-desktop

Tauri paketi CI’da `cargo check` ile derlenir; UI testleri E2 kapsamında genişletilir.
