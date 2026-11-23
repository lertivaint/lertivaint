# Kabuk — rakip olgunluğu (C2)

Chrome/Firefox günlük sürücü **alt kümesi**; ölçek C %100.

| Özellik | Durum | Kod |
|---------|-------|-----|
| Omnibox → HTTPS | ✓ | `navigate_active` |
| Çoklu sekme | ✓ | `new_tab` / `close_tab` |
| Sekme kalıcılığı | ✓ | `persist_if_enabled` |
| Geri / ileri | ✓ | `go_back_active` / `go_forward_active` |
| Yenile | ✓ | `refresh_active` |
| Yer imi sil / yeniden ad | S1 ✓ | `remove_bookmark` / `rename_bookmark` |
| CPF-4.3 yer imi klasör DnD | ✓ | `verify-cpf4-bookmark-folder-dnd.mjs` |
| CPF-4.4 indirme rafı (ilerleme/iptal) | ✓ | `verify-cpf4-download-shelf.mjs` |
| CPF-4 Chrome %100 W1 (masaüstü panel toggle) | ✓ | `verify-cpf4-shell-chrome-100-wave1.mjs` |
| CPF-4 Chrome %100 W2 (sekme strip micro-UX) | ✓ | `verify-cpf4-shell-chrome-100-wave2.mjs` |
| CPF-4 Chrome %100 W3 (omnibox öneri / path) | ✓ | `verify-cpf4-shell-chrome-100-wave3.mjs` |
| CPF-4 Chrome %100 W4 (persist / restore operatör) | ✓ | `verify-cpf4-shell-chrome-100-wave4.mjs` |
| CPF-4 Chrome %100 W5 (profil / ayar hub) | ✓ | `verify-cpf4-shell-chrome-100-wave5.mjs` |
| CPF-4 Chrome %100 W6 (çoklu pencere) | ✓ | `verify-cpf4-shell-chrome-100-wave6.mjs` |
| CPF-4 Chrome %100 W7 (indirme / bookmark cilası) | ✓ | `verify-cpf4-shell-chrome-100-wave7.mjs` |
| CPF-4 Chrome %100 W8 (rubrik 100 + program kapanış) | ✓ | `verify-cpf4-shell-chrome-100-wave8.mjs` |
| CPF-4 Chrome %100 W9 (ayar kategori / profil yolu) | ✓ | `verify-cpf4-shell-chrome-100-wave9.mjs` |
| CPF-4 Chrome %100 W10 (çoklu pencere golden roster) | ✓ | `verify-cpf4-shell-chrome-100-wave10.mjs` |
| CPF-4 Chrome %100 W11 (sekme bağlam menüsü + motion) | ✓ | `verify-cpf4-shell-chrome-100-wave11.mjs` |
| CPF-4 Chrome %100 W12 (kenar durum toast + bağlam koruması) | ✓ | `verify-cpf4-shell-chrome-100-wave12.mjs` |
| CPF-4 Chrome %100 W13 (ince UI cilası / cpf4r5 derinlik) | ✓ | `verify-cpf4-shell-chrome-100-wave13.mjs` |
| CPF-4 Chrome %100 W14 (reel rubrik + operatör signoff) | ✓ | `verify-cpf4-shell-chrome-100-wave14.mjs` |
| CPF-4 Chrome %100 W15 (sekme arama/ses/pencere/hover %100) | ✓ | `verify-cpf4-shell-chrome-100-wave15.mjs` |
| CPF-4 Chrome %100 W16 (omnibox zengin arama/entity/lens/geçmiş %100) | ✓ | `verify-cpf4-shell-chrome-100-wave16.mjs` |
| CPF-4 Chrome %100 W17 (persist kill→restore + telemetry %100) | ✓ | `verify-cpf4-shell-chrome-100-wave17.mjs` |
| CPF-4 Chrome %100 W18 (WCAG/VoiceOver/yan panel/focus-visible %100) | ✓ | `verify-cpf4-shell-chrome-100-wave18.mjs` |
| CPF-4 Chrome %100 W19 (profil/ayar sync+ görünüm + tam ağaç %100) | ✓ | `verify-cpf4-shell-chrome-100-wave19.mjs` |
| CPF-4 Chrome %100 W20 (çoklu pencere: sekme↔pencere + önizleme %100) | ✓ | `verify-cpf4-shell-chrome-100-wave20.mjs` |
| CPF-4 Chrome %100 W21 (indirme rafı + bookmark çubuğu %100, 4.3–4.4) | ✓ | `verify-cpf4-shell-chrome-100-wave21.mjs` |
| a11y tablist | ✓ | `verify-e2-shell` |
| Klavye `:focus-visible` | ✓ | `verify-e2-shell` |
| Chrome kabuk dalga işaretleri P40–P50 | ✓ | `CHROME_SHELL_WAVES_PROGRAM_WAVE_ID` + tur snapshot |
| Firefox / Chrome günlük sürücü B2 turu | ✓ | `verify-b2-shell-e2e.mjs` |
| CPF-4 R5 kabuk dalga (`shell_chrome_parity_status`) | ✓ | `verify-cpf4-shell-parity.mjs` |
| CPF-4R-0 günlük sürücü golden (`daily_driver_*`) | ✓ | `verify-cpf4r0-shell-mac-daily.mjs` |
| CPF-4R-1 omnibox R5 (`shell_omnibox_parity_status`) | ✓ | `verify-cpf4r1-omnibox.mjs` |
| CPF-4R-2 sekme şeridi (`shell_tab_group_parity_status`) | ✓ | `verify-cpf4r2-tabs.mjs` |
| CPF-4R-3 oturum geri yükleme + telemetri (`data-cpf4r3-session-event-*`) | ✓ | `verify-cpf4r3-session.mjs` |
| CPF-4R-4 profil + ayar arama + güvenlik hub (`settings-search-input`) | ✓ | `verify-cpf4r4-profiles.mjs` |
| CPF-4R-5 UI cilası + dmg rubrik ≥74 (`data-cpf4r5-daily-rubric-percent`) | ✓ | `verify-cpf4r5-ui.mjs` |
| CPF-4R-6 çoklu pencere (`shell_multi_window_parity_status`) | ✓ | `verify-cpf4r6-windows.mjs` |
| CPF-4R-7 program kapanışı (`shell_cpf4r_program_parity_status`) | ✓ | `verify-cpf4r7-program-signoff.mjs` |
| CPF-5 sandbox (`shell_sandbox_parity_status`) | ✓ | `verify-cpf5-sandbox-security.mjs` |
| CPF-5R-0 platform matrisi (`shell_sandbox_parity_status` + `cpf5r0`) | ✓ | `verify-cpf5r0-sandbox-platform.mjs` |
| CPF-5R-1 macOS helper + seatbelt (`cpf5r1`) | ✓ | `verify-cpf5r1-macos-sandbox.mjs` |
| CPF-5R-2 Windows stub + site slots (`cpf5r2`) | ✓ | `verify-cpf5r2-windows-sandbox.mjs` |
| CPF-5R-3 güvenlik paneli (`cpf5r3` / site permissions) | ✓ | `verify-cpf5r3-security-panel.mjs` |
| CPF-5R-4 SDL üretim (`cpf5r4` / `sdl_production_gate`) | ✓ | `verify-cpf5r4-sdl-release.mjs` |
| CPF-5R-7 program kapanış (`shell_cpf5r_program_parity_status`) | ✓ | `verify-cpf5r7-program-signoff.mjs` |
| CPF-6 web compat (`shell_web_compat_parity_status`) | ✓ | `verify-cpf6-web-compat.mjs` |
| CPF-6R-0 fixture kataloğu (`cpf6r0`) | ✓ | `verify-cpf6r0-web-compat-catalog.mjs` |
| CPF-6R-1 golden canlı smoke (`cpf6r1`) | ✓ | `verify-cpf6r1-golden-smoke.mjs` |
| CPF-6R-2 kırılma raporu (`cpf6r2`) | ✓ | `verify-cpf6r2-breakage-report.mjs` |
| CPF-6R-3 WPT alt küme (`cpf6r3`) | ✓ | `verify-cpf6r3-wpt-subset.mjs` |
| CPF-6R-4 golden canlı 50 (`cpf6r4`) | ✓ | `verify-cpf6r4-golden-fifty.mjs` |
| CPF-6R-7 program kapanış (`shell_cpf6r_program_parity_status`) | ✓ | `verify-cpf6r7-program-signoff.mjs` |
| CPF-7 extensions MV3 (`shell_extensions_parity_status`) | ✓ | `verify-cpf7-extensions-mv3.mjs` |
| CPF-7R-0 referans kataloğu (`cpf7r0`) | ✓ | `verify-cpf7r0-reference-catalog.mjs` |
| CPF-7R-1 runtime host smoke (`cpf7r1`) | ✓ | `verify-cpf7r1-runtime-host-smoke.mjs` |
| CPF-7R-2 sideload + digest (`cpf7r2`) | ✓ | `verify-cpf7r2-sideload-signature.mjs` |
| CPF-7R-3 referans golden yeşil (`cpf7r3`) | ✓ | `verify-cpf7r3-golden-green.mjs` |
| CPF-7R-7 program kapanış (`shell_cpf7r_program_parity_status`) | ✓ | `verify-cpf7r7-program-signoff.mjs` |
| CPF-8R-0 DevTools kataloğu (`cpf8r0`) | ✓ | `verify-cpf8r0-devtools-catalog.mjs` |
| CPF-8R-7 program kapanışı (`shell_cpf8r_program_parity_status`) | ✓ | `verify-cpf8r7-program-signoff.mjs` |
| CPF-8 DevTools (`shell_devtools_parity_status`) | ✓ | `verify-cpf8-devtools.mjs` |
| CPF-9R-7 program kapanışı (`shell_cpf9r_program_parity_status`) | ✓ | `verify-cpf9r7-program-signoff.mjs` |
| CPF-9 Sync/PWA (`shell_sync_pwa_parity_status`) | ✓ | `verify-cpf9-sync-pwa.mjs` |
| CPF-10R-7 program kapanışı (`shell_cpf10r_program_parity_status`) | ✓ | `verify-cpf10r7-program-signoff.mjs` |
| CPF-10 dağıtım (`shell_distribution_parity_status`) | ✓ | `verify-cpf10-distribution.mjs` |
| CPF-11R-7 program kapanışı (`shell_cpf11r_program_parity_status`) | ✓ | `verify-cpf11r7-program-signoff.mjs` |
| CPF-11 Lertiva (`shell_lertiva_parity_status`) | ✓ | `verify-cpf11-lertiva-integration.mjs` |
| CPF-12R-7 program kapanışı (`shell_cpf12r_program_parity_status`) | ✓ | `verify-cpf12r7-program-signoff.mjs` |
| CPF-12 mobil (`shell_mobile_parity_status`) | ✓ | `verify-cpf12-mobile.mjs` |
| CPF tüketici yüzey programı (`shell_cpf_consumer_surface_parity_status`) | ✓ | `verify-cpf-consumer-surface-program.mjs` |
| CPF-PROGRAM-R-7 master (`shell_cpf_program_r7_parity_status`) | ✓ | `verify-cpfprogramr7-program-signoff.mjs` |
| CPF Intel saha programı (`shell_cpf_intel_field_program_parity_status`) | ✓ | `verify-cpf-intel-field-program-signoff.mjs` (+ tüketici yüzey + PROGRAM-R-7) |
| Intel CPF-3…12 + PROGRAM-R-7 (`cpf-intel-field-program-chain-v1`) | ✓ | `mac-explorer-cpf-intel-field-program-signoff-smoke.sh` · `verify-cpf-intel-field-program-signoff.mjs` · ship: `verify-cpf-intel-field-program-chain.mjs` |
| Intel saha suite (`shell_intel_field_saha_suite_parity_status`) | ✓ | `verify-intel-field-saha-suite.mjs` · `mac-explorer-intel-field-saha-suite.sh` |
| CPF-4 Intel günlük sürücü (`shell_cpf4_intel_field_signoff_parity_status`) | ✓ | `mac-explorer-cpf4-intel-field-signoff-smoke.sh` · `verify-cpf4-intel-field-signoff.mjs` (+ Intel saha suite + CPF-3 + R-7) · zincir: `cpf4-intel-field-chain-v1` |
| CPF-5 Intel günlük sürücü (`shell_cpf5_intel_field_signoff_parity_status`) | ✓ | `mac-explorer-cpf5-intel-field-signoff-smoke.sh` · `verify-cpf5-intel-field-signoff.mjs` (+ CPF-4 Intel + sandbox + R-7) · zincir: `cpf5-intel-field-chain-v1` |
| CPF-6 Intel günlük sürücü (`shell_cpf6_intel_field_signoff_parity_status`) | ✓ | `mac-explorer-cpf6-intel-field-signoff-smoke.sh` · `verify-cpf6-intel-field-signoff.mjs` (+ CPF-5 Intel + web compat + R-7) · zincir: `cpf6-intel-field-chain-v1` |
| CPF-7 Intel günlük sürücü (`shell_cpf7_intel_field_signoff_parity_status`) | ✓ | `mac-explorer-cpf7-intel-field-signoff-smoke.sh` · `verify-cpf7-intel-field-signoff.mjs` (+ CPF-6 Intel + uzantılar + R-7) · zincir: `cpf7-intel-field-chain-v1` |
| CPF-8 Intel günlük sürücü (`shell_cpf8_intel_field_signoff_parity_status`) | ✓ | `mac-explorer-cpf8-intel-field-signoff-smoke.sh` · `verify-cpf8-intel-field-signoff.mjs` (+ CPF-7 Intel + DevTools + R-7) · zincir: `cpf8-intel-field-chain-v1` |
| CPF-9 Intel günlük sürücü (`shell_cpf9_intel_field_signoff_parity_status`) | ✓ | `mac-explorer-cpf9-intel-field-signoff-smoke.sh` · `verify-cpf9-intel-field-signoff.mjs` (+ CPF-8 Intel + Sync/PWA + R-7) · zincir: `cpf9-intel-field-chain-v1` |
| CPF-10 Intel günlük sürücü (`shell_cpf10_intel_field_signoff_parity_status`) | ✓ | `mac-explorer-cpf10-intel-field-signoff-smoke.sh` · `verify-cpf10-intel-field-signoff.mjs` (+ CPF-9 Intel + Distribution + R-7) · zincir: `cpf10-intel-field-chain-v1` |
| CPF-11 Intel günlük sürücü (`shell_cpf11_intel_field_signoff_parity_status`) | ✓ | `mac-explorer-cpf11-intel-field-signoff-smoke.sh` · `verify-cpf11-intel-field-signoff.mjs` (+ CPF-10 Intel + Lertiva + R-7) · zincir: `cpf11-intel-field-chain-v1` |
| CPF-12 Intel günlük sürücü (`shell_cpf12_intel_field_signoff_parity_status`) | ✓ | `mac-explorer-cpf12-intel-field-signoff-smoke.sh` · `verify-cpf12-intel-field-signoff.mjs` (+ CPF-11 Intel + Mobile + R-7) · zincir: `cpf12-intel-field-chain-v1` |
| Shell Intel saha programı (`shell_intel_field_program_parity_status`) | ✓ | `verify-shell-intel-field-program-signoff.mjs` (+ CPF Intel + C2→B2 stack) |
| Shell Intel CPF + kabuk stack (`shell-intel-field-program-chain-v1`) | ✓ | `mac-explorer-shell-intel-field-program-signoff-smoke.sh` · `verify-shell-intel-field-program-signoff.mjs` · ship: `verify-shell-intel-field-program-chain.mjs` |
| CPF-C2-PROGRAM (`shell_cpf_c2_program_parity_status`) | ✓ | `verify-cpfc2program-program-signoff.mjs` |
| CPF-SHELL-CHROME-PROGRAM (`shell_cpf_shell_chrome_program_parity_status`) | ✓ | `verify-cpfshellchromeprogram-program-signoff.mjs` |
| CPF-SHELL-PROGRAM-KAPANIS (`shell_cpf_shell_program_kapanis_parity_status`) | ✓ | `verify-cpfshellprogramkapanis-program-signoff.mjs` |
| CPF-SHELL-CHROME-PROGRAM-COMPLETE (`shell_cpf_shell_chrome_program_complete_parity_status`) | ✓ | `verify-cpfshellchromeprogramcomplete-program-signoff.mjs` + `verify-shell-chrome-program-complete.mjs` (P50 + Chrome %100 W14 + C2) |
| CPF-SHELL-REAL-COMPETITOR-PROGRAM (`shell_cpf_shell_real_competitor_program_parity_status`) | ✓ | `verify-cpfshellrealcompetitorprogram-program-signoff.mjs` + `verify-real-competitor-ux.mjs` |
| CPF-SHELL-C2-PROGRAM-KAPANIS (`shell_cpf_shell_c2_program_kapanis_parity_status`) | ✓ | `verify-cpfshellc2programkapanis-program-signoff.mjs` + `verify-c2-shell-competitor.mjs` |
| CPF-SHELL-B2-PROGRAM-KAPANIS (`shell_cpf_shell_b2_program_kapanis_parity_status`) | ✓ | `verify-cpfshellb2programkapanis-program-signoff.mjs` + `verify-b2-shell-e2e.mjs` |

**Kapanış:** `cargo test -p lertiva-shell c2_shell_competitor_gate` + `verify-c2-shell-competitor.mjs` + `verify-shell-chrome-program-complete.mjs` + `node scripts/verify-cpf4-shell-parity.mjs` + `node scripts/verify-cpf4r0-shell-mac-daily.mjs` + `node scripts/verify-cpf4r1-omnibox.mjs` + `node scripts/verify-cpf4r2-tabs.mjs` + `node scripts/verify-cpf4r3-session.mjs` + `node scripts/verify-cpf4r4-profiles.mjs` + `node scripts/verify-cpf4r5-ui.mjs` + `node scripts/verify-cpf4r6-windows.mjs` + `node scripts/verify-cpf4r7-program-signoff.mjs` + `node scripts/verify-cpf5r0-sandbox-platform.mjs` + `node scripts/verify-cpf5r1-macos-sandbox.mjs` + `node scripts/verify-cpf5r2-windows-sandbox.mjs` + `node scripts/verify-cpf5r3-security-panel.mjs` + `node scripts/verify-cpf5r4-sdl-release.mjs` + `node scripts/verify-cpf5r7-program-signoff.mjs` + `node scripts/verify-cpf6r0-web-compat-catalog.mjs` + `node scripts/verify-cpf6r1-golden-smoke.mjs` + `node scripts/verify-cpf6r2-breakage-report.mjs` + `node scripts/verify-cpf6r3-wpt-subset.mjs` + `node scripts/verify-cpf6r4-golden-fifty.mjs` + `node scripts/verify-cpf6r7-program-signoff.mjs` + `node scripts/verify-cpf7r0-reference-catalog.mjs` + `node scripts/verify-cpf7r1-runtime-host-smoke.mjs` + `node scripts/verify-cpf7r2-sideload-signature.mjs` + `node scripts/verify-cpf7r3-golden-green.mjs` + `node scripts/verify-cpf7r7-program-signoff.mjs` + `node scripts/verify-cpf8r0-devtools-catalog.mjs` + `node scripts/verify-cpf8-devtools.mjs` + `node scripts/verify-cpf8r7-program-signoff.mjs` + `node scripts/verify-cpf9-sync-pwa.mjs` + `node scripts/verify-cpf9r7-program-signoff.mjs` + `node scripts/verify-cpf10-distribution.mjs` + `node scripts/verify-cpf10r7-program-signoff.mjs` + `node scripts/verify-cpf11-lertiva-integration.mjs` + `node scripts/verify-cpf11r7-program-signoff.mjs` + `node scripts/verify-cpf12-mobile.mjs` + `node scripts/verify-cpf12r7-program-signoff.mjs` + `node scripts/verify-cpfprogramr7-program-signoff.mjs` + `node scripts/verify-cpfc2program-program-signoff.mjs` + `node scripts/verify-cpfshellchromeprogram-program-signoff.mjs` + `node scripts/verify-cpfshellprogramkapanis-program-signoff.mjs` + `node scripts/verify-cpfshellchromeprogramcomplete-program-signoff.mjs` + `node scripts/verify-cpfshellrealcompetitorprogram-program-signoff.mjs` + `node scripts/verify-real-competitor-ux.mjs` + `node scripts/verify-cpfshellc2programkapanis-program-signoff.mjs` + `node scripts/verify-b2-shell-e2e.mjs` + `node scripts/verify-cpfshellb2programkapanis-program-signoff.mjs`
