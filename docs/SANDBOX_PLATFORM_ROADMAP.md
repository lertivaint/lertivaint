# Sandbox — Win / macOS (B4 stub)

Linux üretim kapısı: [SANDBOX_CAPABILITIES.md](SANDBOX_CAPABILITIES.md) + `LINUX_CAPABILITY_MATRIX`.

| Platform | Faz | Gate stub | Ürün hedefi |
|----------|-----|-----------|-------------|
| **Linux** | B4 ✓ | `verify-b4-sandbox-linux-parity.mjs` | capability + (B4.1) seccomp BPF |
| **Windows** | B4 stub | `windows-stub-gate` — AppContainer / job object ADR | B4.2 |
| **macOS** | B4 stub | `macos-stub-gate` — seatbelt profil ADR | B4.2 |

Kod: `lertiva_core::sandbox::platform_sandbox_phase()` — Linux dışında stub etiketi döner (CI Linux’ta linux-matrix).
