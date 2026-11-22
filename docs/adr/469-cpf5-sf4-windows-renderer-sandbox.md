# ADR-469: CPF-5 SF-4 — Windows renderer sandbox (Job Object + AppContainer yolu)

## Durum

Kabul edildi (CPF-5 saha %100 — SF-4).

## Bağlam

Linux B4.1 seccomp (SF-3) ve macOS Seatbelt (SF-2) üretim yolları vardı. Windows hâlâ `windows-stub` fazındaydı; renderer child için iş nesnesi (job object) ve ileride AppContainer/restricted token genişlemesi gerekir.

## Karar

1. **Aşama 1 (SF-4):** `explorer-renderer` başlangıcında, `LERTIVAINT_WINDOWS_JOB_OBJECT=1` + sandbox enforcement iken geçerli süreci **Job Object**'e atamak (`CreateJobObjectW` + `AssignProcessToJobObject`).
2. **Aşama 2 (planlı):** AppContainer + restricted token — aynı env ailesi (`LERTIVAINT_WINDOWS_APPCONTAINER`); çekirdek API şimdilik dokümante, uygulama SF-4 sonrası daraltma.
3. **Feature / tercih:** `ShellSettings.production_sandbox_enabled` (SF-2) Windows’ta `LERTIVAINT_WINDOWS_JOB_OBJECT` senkronlar.
4. **Faz etiketi:** `PlatformSandboxPhase::WindowsJobObject` job yolu aktifken; aksi `WindowsStub`.
5. **Saha `field_tier`:** `windows_job_production`.

## Sınırlar

- Job object tek process ataması; alt süreçler (CEF GPU) ayrı dalga.
- Win CI ürün smoke opsiyonel (`verify-b4-windows-sandbox-product.mjs` — kod/doküman kapısı; self-hosted Win worker sonra).

## Doğrulama

- `node scripts/verify-cpf5-sandbox-sf4-windows-job.mjs`
- `node scripts/verify-b4-windows-sandbox-product.mjs`
- `node scripts/verify-cpf5r2-windows-sandbox.mjs`