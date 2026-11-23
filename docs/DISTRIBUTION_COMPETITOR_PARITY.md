# Dağıtım — rakip olgunluğu (C7)

Chrome güncelleme kanalı beklentisi: imzalı artefakt, Tauri updater manifest, çoklu OS CI.

| Alan | Chrome karşılığı | Durum |
|------|------------------|-------|
| macOS notarize + staple | auto-update trust | ✓ `release.yml` + B7 |
| Windows Authenticode | signed installer | ✓ release workflow |
| Linux deb/AppImage | platform packages | ✓ `desktop-linux` |
| Updater prod endpoint | update server | ✓ `lertivault.xyz` vitrin |

**CPF-10:** `shell_distribution_parity_status` + vitrin fixture `testdata/distribution/cpf10-updater-fixture.json`.

**Kapanış:** `verify-c7-distribution-competitor.mjs` + `node scripts/verify-cpf10-distribution.mjs`

**R1 macOS Ayarlar metni:** `node scripts/verify-cpf10-distribution-r1-macos-ui.mjs`

**Intel günlük (CPF-9 sonrası):** `bash scripts/mac-explorer-cpf10-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"`

**Kontrat:** `cpf10-intel-field-chain-v1` · **Verify:** `node scripts/verify-cpf10-intel-field-chain.mjs` · **Repo kapısı:** `node scripts/verify-cpf10-intel-field-signoff.mjs`