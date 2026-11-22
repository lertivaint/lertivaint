# Linux seccomp (B4 — sıkılaştırma planı)

**Şimdi (B4.1 / SF-3):** yetenek matrisi + renderer child’da `PR_SET_NO_NEW_PRIVS` + BPF (`linux_seccomp.rs`).

| Aşama | `linux_seccomp_profile_label()` | Durum |
|-------|-----------------------------------|--------|
| v0 | `capability-only` | matris + site-per-process |
| v1 | `bpf-renderer-minimal` | **aktif** — varsayılan enforce/production yolunda; `explorer-renderer` attach |

Gelecek env (rezerve): `LERTIVAINT_SECCOMP_PROFILE=capability-only` (varsayılan).

Doğrulama: `verify-b4-sandbox-linux-parity.mjs` doküman + kod etiketini kontrol eder.
