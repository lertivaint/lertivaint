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
| `lertiva-policy` | Mixed content + CSP stub unit | `policy_integration` üretim yolu |
| `lertiva-net` | URL parse + redirect zinciri | fuzz + unit |

Tam satır/branch coverage yüzdesi şimdilik **hedef değil**; E3+ sonrası `llvm-cov` eklenebilir.

## Explorer-desktop

Tauri paketi CI’da `cargo check` ile derlenir; UI testleri E2 kapsamında genişletilir.
