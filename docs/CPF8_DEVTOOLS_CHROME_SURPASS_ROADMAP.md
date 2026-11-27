# CPF-8 — Chrome DevTools’u geçme yol haritası (DT-7…DT-13)

**Kontrat üst plan:** `cpf8-devtools-chrome-surpass-roadmap-v1`  
**Ölçüm:** `shell_devtools_parity_status` → panel başına `*_competitor_ux_percent` + `field_completeness_percent`

| Faz | Kontrat | Hedef | Durum |
|-----|---------|-------|--------|
| **P0 DT-7** | `cpf8-dt7-p0-shell-page-labels-v1` | Kabuk vs sayfa etiketleri; port kapalı yönlendirme | Tamam |
| **P1 DT-8** | `cpf8-dt8-application-privacy-panels-v1` | Application + Privacy dock + ⌥⌘ kısayollar | Tamam (#1341) |
| **P2 DT-9** | `cpf8-dt9-pml-ceiling-100-v1` | Performance/Memory/Lighthouse rubrik tavanı %100 | Tamam (#1342) |
| **P3 DT-10** | `cpf8-dt10-lertiva-only-overlays-v1` | OSR/IPC/sandbox timeline (Chrome’da yok) | Tamam (#1344) |
| **P4 DT-11** | `cpf8-dt11-recorder-cdp-v1` | Recorder + CI replay | Tamam (#1345) |
| **P5 DT-12** | `cpf8-dt12-chrome-surpass-signoff-v1` | DT-7…11 zincir + Playwright | Tamam (#1347) |
| **P6 DT-13** | `cpf8-dt13-surpass-field-mac-v1` | Mac saha %100 (`field-signoff`) | Bu dal |

## %100 tanımı (her faz)

1. **Repo verify** — ilgili `scripts/verify-cpf8-dt*-*.mjs` yeşil  
2. **Rubrik** — `lertiva_core::devtools` alan yüzdeleri hedef tavan (strict + fixture)  
3. **E2E** — en az bir Playwright smoke (dock veya kısayol)  
4. **Saha** — `cpf8-devtools-status-last.json` `field_completeness_percent` ≥ 95 (günlük) / 100 (strict)

## P0 kabul (DT-7)

- Dock başlığında **Sayfa (CEF/Chromium)** rozeti  
- Kabuk Web Inspector düğmeleri **Kabuk (WebKit)** olarak etiketli  
- F12 / toolbar / panel kısayolları port kapalıyken sessiz kalmaz → Ayarlar DevTools paneli açılır  
- `cpf8_shell_webview_inspector_labeled` rust kapısı gömülü UI işaretlerini doğrular

Doğrulama: `node scripts/verify-cpf8-dt7-p0-shell-page-labels.mjs`

## P1 kabul (DT-8)

- Application (`panel=application`) ve Privacy (`panel=security`) dock düğmeleri + `shell_page_*_frontend`
- Dock üstü CDP hedef seçici (`shell_devtools_page_targets`)
- Device toolbar — dock iframe genişlik ön ayarları (390 / 768 / 1280)
- ⌥⌘A Application, ⌥⌘E Privacy kısayolları

Doğrulama: `node scripts/verify-cpf8-dt8-application-privacy-panels.mjs`

## P2 kabul (DT-9)

- PML/Lighthouse rubrik tavanı **%100** (`CPF8_PML_IN_APP_COMPLETE_PERCENT`)
- Strict signoff ile `full_parity_targeted=true`
- Ayarlar ve `shell-chrome.js` PML damgaları %100

Doğrulama: `node scripts/verify-cpf8-dt9-pml-ceiling-100.mjs`

## P3 kabul (DT-10)

- Dock’ta **Lertiva timeline** paneli (OSR / shell IPC / sandbox şeritleri)
- `shell_devtools_lertiva_timeline_snapshot` IPC
- ⌥⌘T toggle

Doğrulama: `node scripts/verify-cpf8-dt10-lertiva-only-overlays.mjs`

## P4 kabul (DT-11)

- Recorder (`panel=recorder`) dock düğmesi + `shell_page_recorder_frontend`
- ⌥⌘R — sayfa Recorder dock (port açıkken)
- `testdata/devtools/cpf8-recorder-replay-fixture.json` — CI replay planı (`replay_steps`)

Doğrulama: `node scripts/verify-cpf8-dt11-recorder-cdp.mjs`

## P5 kabul (DT-12)

- DT-7…DT-11 verify betikleri tek komutta
- Playwright: `e2e/cpf8-devtools-dt7-dt11-surpass.spec.mjs` (etiketler, timeline, recorder)
- Mac saha (opsiyonel): `bash scripts/mac-explorer-cpf8-dt7-dt11-surpass-chain.sh --mac-smoke`

Doğrulama: `node scripts/verify-cpf8-dt12-chrome-surpass-signoff.mjs`

## P6 kabul (DT-13) — Saha

Repo kapısı yeşil; **%100 saha** yalnızca Mac operatör kaydı ile tamamlanır.

```bash
# Repo (her platform)
node scripts/verify-cpf8-dt13-surpass-field-mac.mjs

# Mac — build + smoke + DT-6 field signoff
bash scripts/mac-explorer-cpf8-dt7-dt11-surpass-chain.sh --mac-smoke --field-signoff
# veya dmg yolu:
bash scripts/mac-explorer-cpf8-dt7-dt11-surpass-chain.sh --mac-smoke --field-signoff "/Applications/Lertivaint Explorer.app"
```

Operatör çıktısı: `~/Library/Application Support/lertivaint/cpf8-devtools-field-100-signoff-last.json` (`field_completeness_percent` ≥ `CPF8_FIELD_MACOS_DAILY_MIN_PERCENT`, varsayılan 95).

Doğrulama: `node scripts/verify-cpf8-dt13-surpass-field-mac.mjs`