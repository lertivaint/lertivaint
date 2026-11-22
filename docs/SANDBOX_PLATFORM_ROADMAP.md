# Sandbox — Win / macOS (B4 stub)

Linux üretim kapısı: [SANDBOX_CAPABILITIES.md](SANDBOX_CAPABILITIES.md) + `LINUX_CAPABILITY_MATRIX`.

| Platform | Faz | Gate stub | Ürün hedefi |
|----------|-----|-----------|-------------|
| **Linux** | B4 ✓ | `verify-b4-sandbox-linux-parity.mjs` | capability + (B4.1) seccomp BPF |
| **Windows** | B4.2 SF-4 ✓ job | `windows-job-object` — ADR-469; AppContainer sonraki | B4.3 AppContainer |
| **macOS** | B4 stub → ürün UD5.1 | `macos-stub-gate` + `macos-renderer-seatbelt.sb` + `LERTIVAINT_MACOS_SEATBELT_RENDERER` | B4.2 tam profil |

Kod: `lertiva_core::sandbox::platform_sandbox_phase()` — Linux dışında stub etiketi döner (CI Linux’ta linux-matrix).

**CPF-5:** Explorer kabuğu `shell_sandbox_parity_status` ile üretim sandbox özetini IPC’ler; ayarlar panelinde görünür.

**CPF-5R-0 baz (saha):** `cpf5-sandbox-baseline-v1` — `field_tier`, `field_completeness_percent`, `shell_export_sandbox_parity_status_json` → `docs/CPF5_SANDBOX_100.md` · `verify-cpf5-sandbox-r0-baseline.mjs`.

**CPF-5R-0:** Linux capability matrisi (6 satır) + stub kapı v2 + seccomp etiketi; dalga `0.0.88-cpf5r0-sandbox-platform` · `verify-cpf5r0-sandbox-platform.mjs`.

**CPF-5R-1:** macOS `cef_subprocess_helper` sözleşmesi (ADR-014) + `macos-renderer-seatbelt.sb`; dalga `0.0.89-cpf5r1-macos-sandbox` · `verify-cpf5r1-macos-sandbox.mjs`.

**CPF-5R-2:** Windows `windows-stub-gate` yol haritası + `RendererHost::site_per_process_status`; dalga `0.0.90-cpf5r2-windows-sandbox` · `verify-cpf5r2-windows-sandbox.mjs`.

**CPF-5R-3:** Site izinleri paneli (3 tür) + `shell_site_permissions_panel`; dalga `0.0.91-cpf5r3-security-panel` · `verify-cpf5r3-security-panel.mjs`.

**CPF-5R-4:** SDL üretim gate (`sdl_production_gate` / E8); dalga `0.0.92-cpf5r4-sdl-release` · `verify-cpf5r4-sdl-release.mjs`.

**CPF-5R-7:** CPF-5R-0…4 program kapanışı; son faz `0.0.92-cpf5r4-sdl-release` · `verify-cpf5r7-program-signoff.mjs`.
