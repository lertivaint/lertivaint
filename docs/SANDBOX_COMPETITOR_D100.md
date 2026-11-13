# Sandbox — rakip derinliği %100 (ölçek D, C4)

Chrome/Firefox **süreç izolasyonu** referansı: capability matrisi, site-per-process stub, seccomp BPF allowlist, Win/mac stub v2.

| Alan | Durum | Kod |
|------|--------|-----|
| Capability matrisi (B4) | ✓ | `LINUX_CAPABILITY_MATRIX` |
| Seccomp BPF ≥12 syscall | ✓ | `BPF_RENDERER_MINIMAL_SYSCALLS` |
| Platform stub v2 | ✓ | `platform_stub_gate_v2_ready` |
| Site isolation stub | ✓ | `site_isolation_stub_status` |
| GPU/CEF ayrımı | ✓ | `gpu_process_split_ready` |
| Derinlik kapısı | ✓ | `c4_sandbox_depth_competitor_gate` |
| Explorer host | ✓ | `sandbox_depth_host_status` |

```bash
node scripts/verify-c4-deepening-d100.mjs
```

**Ölçek C** (`verify-c4-sandbox-competitor.mjs`) dar sözleşme; **D100** bu belge + derinleştirme scripti.
