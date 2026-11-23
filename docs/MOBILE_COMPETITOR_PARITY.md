# Mobil — rakip olgunluğu (C12)

Safari/Chrome mobil %100 değil; program tanımı = Android MVP ship gate + iOS pipeline + masaüstü parite tablosu.

| Kapı | Durum |
|------|-------|
| Navigate + tab stub | ✓ `navigate_stub` |
| OSR stub yüzeyi | ✓ `osr_stub_surface` |
| APK static gate | ✓ `android-debug-apk-gate.json` |
| iOS pipeline doc | ✓ `IOS_BUILD_PIPELINE.md` |
| Paylaşılan sync (CPF-9) | ✓ `SYNC_COMPETITOR_PARITY.md` |

**CPF-12:** `shell_mobile_parity_status` + ship fixture `testdata/mobile/cpf12-ship-fixture.json`.

**Kapanış:** `verify-c12-mobile-competitor.mjs` + `node scripts/verify-cpf12-mobile.mjs` + `c12_competitor_mobile_parity`

**R1 macOS Ayarlar metni:** `node scripts/verify-cpf12-mobile-r1-macos-ui.mjs`

**Intel günlük (CPF-11 sonrası, CPF-1…12 kapanış):** `bash scripts/mac-explorer-cpf12-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"`

**Kontrat:** `cpf12-intel-field-chain-v1` · **Verify:** `node scripts/verify-cpf12-intel-field-chain.mjs` · **Repo kapısı:** `node scripts/verify-cpf12-intel-field-signoff.mjs`