# Linux seccomp (B4 — sıkılaştırma planı)

**Şimdi (B4):** yetenek matrisi + `LERTIVAINT_SANDBOX_ENFORCE` ile süreç modeli; **BPF seccomp profili henüz uygulanmıyor**.

| Aşama | `linux_seccomp_profile_label()` | Durum |
|-------|-----------------------------------|--------|
| v0 | `capability-only` | **aktif** — matris + site-per-process |
| v1 | `bpf-renderer-minimal` | plan (B4.1) — renderer syscall allowlist |

Gelecek env (rezerve): `LERTIVAINT_SECCOMP_PROFILE=capability-only` (varsayılan).

Doğrulama: `verify-b4-sandbox-linux-parity.mjs` doküman + kod etiketini kontrol eder.
