# Merge + deploy kontrol kapısı

## Merge sırası (A0 → ürün)

```text
#537 plan → integration (program-e1-e13)
#477 integration → main (A0 + program)
#538 b1-rust-product → integration (ürün B1–B13, 13/13)
#543 product-development-wave-1 → main (UD0–UD6; A0.PD) · `cursor/product-development-wave-1-7ba5`
#571…#581 shell-product S0–S10 → main (yığın; tepe #581 · `cursor/shell-product-s10-7ba5`)
```

Ürün dalı ayrıntı: [PRODUCT_DEVELOPMENT_MERGE_A0.md](PRODUCT_DEVELOPMENT_MERGE_A0.md).  
Kabuk ürün: [SHELL_PRODUCT_MERGE.md](SHELL_PRODUCT_MERGE.md).  
Chrome P0 (S12–S14): [SHELL_CHROME_P0_MERGE.md](SHELL_CHROME_P0_MERGE.md) · `cursor/shell-chrome-p0-s14-7ba5`

Chrome P1 (S16–S19): [SHELL_CHROME_P1_MERGE.md](SHELL_CHROME_P1_MERGE.md) · `cursor/shell-chrome-p1-s19-7ba5`

Chrome P2 (S21–S26): [SHELL_CHROME_P2_MERGE.md](SHELL_CHROME_P2_MERGE.md) · `cursor/shell-chrome-p2-s26-7ba5`

Chrome P3 (S28–S35): [SHELL_CHROME_P3_MERGE.md](SHELL_CHROME_P3_MERGE.md) · `cursor/shell-chrome-p3-s35-7ba5`

Chrome P4 (S37–S41): [SHELL_CHROME_P4_MERGE.md](SHELL_CHROME_P4_MERGE.md) · `cursor/shell-chrome-p4-s41-7ba5`

Chrome P5 (S43–S50): [SHELL_CHROME_P5_MERGE.md](SHELL_CHROME_P5_MERGE.md) · `cursor/shell-chrome-p5-s50-7ba5`

Chrome P6 (S52–S54): [SHELL_CHROME_P6_MERGE.md](SHELL_CHROME_P6_MERGE.md) · `cursor/shell-chrome-p6-s54-7ba5`

Chrome P7 (S56–S68): [SHELL_CHROME_P7_MERGE.md](SHELL_CHROME_P7_MERGE.md) · `cursor/shell-chrome-p7-s68-7ba5`

Chrome P8 (S70–S74): [SHELL_CHROME_P8_MERGE.md](SHELL_CHROME_P8_MERGE.md) · `cursor/shell-chrome-p8-s74-7ba5`

Chrome P9 (S76–S80): [SHELL_CHROME_P9_MERGE.md](SHELL_CHROME_P9_MERGE.md) · `cursor/shell-chrome-p9-s80-7ba5`

Chrome P10 (S82–S85): [SHELL_CHROME_P10_MERGE.md](SHELL_CHROME_P10_MERGE.md) · `cursor/shell-chrome-p10-s85-7ba5`

Chrome P11 (S87–S89): [SHELL_CHROME_P11_MERGE.md](SHELL_CHROME_P11_MERGE.md) · `cursor/shell-chrome-p11-s89-7ba5`

Chrome P12 (S91–S92): [SHELL_CHROME_P12_MERGE.md](SHELL_CHROME_P12_MERGE.md) · `cursor/shell-chrome-p12-s92-7ba5`

Chrome P13 (S94–S95): [SHELL_CHROME_P13_MERGE.md](SHELL_CHROME_P13_MERGE.md) · `cursor/shell-chrome-p13-s95-7ba5`

Chrome P14 (S97–S98): [SHELL_CHROME_P14_MERGE.md](SHELL_CHROME_P14_MERGE.md) · `cursor/shell-chrome-p14-s98-7ba5`

Chrome P15 (S100–S101): [SHELL_CHROME_P15_MERGE.md](SHELL_CHROME_P15_MERGE.md) · `cursor/shell-chrome-p15-s101-7ba5`

Chrome P16 (S103–S104): [SHELL_CHROME_P16_MERGE.md](SHELL_CHROME_P16_MERGE.md) · `cursor/shell-chrome-p16-s104-7ba5`

Chrome P17 (S106–S107): [SHELL_CHROME_P17_MERGE.md](SHELL_CHROME_P17_MERGE.md) · `cursor/shell-chrome-p17-s107-7ba5`

Chrome P18 (S109–S110): [SHELL_CHROME_P18_MERGE.md](SHELL_CHROME_P18_MERGE.md) · `cursor/shell-chrome-p18-s110-7ba5`

Chrome P19 (S112–S113): [SHELL_CHROME_P19_MERGE.md](SHELL_CHROME_P19_MERGE.md) · `cursor/shell-chrome-p19-s113-7ba5`

Chrome P20 (S115–S116): [SHELL_CHROME_P20_MERGE.md](SHELL_CHROME_P20_MERGE.md) · `cursor/shell-chrome-p20-s116-7ba5`

Chrome P21 (S118–S119): [SHELL_CHROME_P21_MERGE.md](SHELL_CHROME_P21_MERGE.md) · `cursor/shell-chrome-p21-s119-7ba5`

Chrome P22 (S121–S122): [SHELL_CHROME_P22_MERGE.md](SHELL_CHROME_P22_MERGE.md) · `cursor/shell-chrome-p22-s122-7ba5`

Chrome P23 (S124–S125): [SHELL_CHROME_P23_MERGE.md](SHELL_CHROME_P23_MERGE.md) · `cursor/shell-chrome-p23-s125-7ba5`

Chrome P24 (S127–S128): main **#724** · `cursor/shell-chrome-p24-merge-7ba5`

Chrome P25 (S130–S131): [SHELL_CHROME_P25_MERGE.md](SHELL_CHROME_P25_MERGE.md) · `cursor/shell-chrome-p25-s131-7ba5`

Chrome P26 (S133–S134): [SHELL_CHROME_P26_MERGE.md](SHELL_CHROME_P26_MERGE.md) · `cursor/shell-chrome-p26-s134-7ba5`

Chrome P27 (S136–S137): [SHELL_CHROME_P27_MERGE.md](SHELL_CHROME_P27_MERGE.md) · `cursor/shell-chrome-p27-s137-7ba5`

Chrome P28 (S139–S140): [SHELL_CHROME_P28_MERGE.md](SHELL_CHROME_P28_MERGE.md) · `cursor/shell-chrome-p28-s140-7ba5`

Chrome P29 (S142–S143): [SHELL_CHROME_P29_MERGE.md](SHELL_CHROME_P29_MERGE.md) · `cursor/shell-chrome-p29-s143-7ba5`

Chrome P30 (S145–S146): [SHELL_CHROME_P30_MERGE.md](SHELL_CHROME_P30_MERGE.md) · `cursor/shell-chrome-p30-s146-7ba5`

Chrome P31 (Option A kapanış): [SHELL_CHROME_P31_MERGE.md](SHELL_CHROME_P31_MERGE.md) · `cursor/shell-chrome-p31-s149-7ba5`

Chrome P32 (a11y teması): [SHELL_CHROME_P32_MERGE.md](SHELL_CHROME_P32_MERGE.md) · `cursor/shell-chrome-p32-s152-7ba5`

Chrome P33 (yan panel duyurusu): [SHELL_CHROME_P33_MERGE.md](SHELL_CHROME_P33_MERGE.md) · `cursor/shell-chrome-p33-s155-7ba5`

Chrome P34 (toggle aria-haspopup): [SHELL_CHROME_P34_MERGE.md](SHELL_CHROME_P34_MERGE.md) · `cursor/shell-chrome-p34-s158-7ba5`

Chrome P35 (toggle aria-keyshortcuts): [SHELL_CHROME_P35_MERGE.md](SHELL_CHROME_P35_MERGE.md) · `cursor/shell-chrome-p35-s161-7ba5`

Chrome P36 (a11y dalga kapanışı): [SHELL_CHROME_P36_MERGE.md](SHELL_CHROME_P36_MERGE.md) · `cursor/shell-chrome-p36-s164-7ba5`

Chrome P37 (panel kapat Escape): [SHELL_CHROME_P37_MERGE.md](SHELL_CHROME_P37_MERGE.md) · `cursor/shell-chrome-p37-s167-7ba5`

Vitrin ürün dalga 2: [VITRIN_PRODUCT_WAVE2.md](VITRIN_PRODUCT_WAVE2.md) · `cursor/vitrin-product-wave2-7ba5`

Chrome P38 (dalga işaretleri): [SHELL_CHROME_P38_MERGE.md](SHELL_CHROME_P38_MERGE.md) · `cursor/shell-chrome-p38-s170-7ba5`

Vitrin ürün dalga 3: [VITRIN_PRODUCT_WAVE3.md](VITRIN_PRODUCT_WAVE3.md) · `cursor/vitrin-product-wave3-7ba5`

Chrome P39 (dalga işaret sync): [SHELL_CHROME_P39_MERGE.md](SHELL_CHROME_P39_MERGE.md) · `cursor/shell-chrome-p39-s173-7ba5`

Vitrin ürün dalga 4: [VITRIN_PRODUCT_WAVE4.md](VITRIN_PRODUCT_WAVE4.md) · `cursor/vitrin-product-wave4-7ba5`

Chrome P40 (shell dalga tur manifesti): [SHELL_CHROME_P40_MERGE.md](SHELL_CHROME_P40_MERGE.md) · `cursor/shell-chrome-p40-s176-7ba5`

Vitrin ürün dalga 5: [VITRIN_PRODUCT_WAVE5.md](VITRIN_PRODUCT_WAVE5.md) · `cursor/vitrin-product-wave5-7ba5`

Chrome P41 (tur dalga işareti): [SHELL_CHROME_P41_MERGE.md](SHELL_CHROME_P41_MERGE.md) · `cursor/shell-chrome-p41-s179-7ba5`

Vitrin ürün dalga 6: [VITRIN_PRODUCT_WAVE6.md](VITRIN_PRODUCT_WAVE6.md) · `cursor/vitrin-product-wave6-7ba5`

Chrome P42 (dalga sync sürümü html): [SHELL_CHROME_P42_MERGE.md](SHELL_CHROME_P42_MERGE.md) · `cursor/shell-chrome-p42-s182-7ba5`

Vitrin ürün dalga 7: [VITRIN_PRODUCT_WAVE7.md](VITRIN_PRODUCT_WAVE7.md) · `cursor/vitrin-product-wave7-7ba5`

Chrome P43 (manifest paket kimliği): [SHELL_CHROME_P43_MERGE.md](SHELL_CHROME_P43_MERGE.md) · `cursor/shell-chrome-p43-s185-7ba5`

Vitrin ürün dalga 8: [VITRIN_PRODUCT_WAVE8.md](VITRIN_PRODUCT_WAVE8.md) · `cursor/vitrin-product-wave8-7ba5`

Chrome P44 (tur snapshot parity): [SHELL_CHROME_P44_MERGE.md](SHELL_CHROME_P44_MERGE.md) · `cursor/shell-chrome-p44-s188-7ba5`

Vitrin ürün dalga 9: [VITRIN_PRODUCT_WAVE9.md](VITRIN_PRODUCT_WAVE9.md) · `cursor/vitrin-product-wave9-7ba5`

Chrome P45 (snapshot dalga işareti): [SHELL_CHROME_P45_MERGE.md](SHELL_CHROME_P45_MERGE.md) · `cursor/shell-chrome-p45-s191-7ba5`

Vitrin ürün dalga 10: [VITRIN_PRODUCT_WAVE10.md](VITRIN_PRODUCT_WAVE10.md) · `cursor/vitrin-product-wave10-7ba5`

Explorer OSR P100 wave 10 sign-off: [EXPLORER_OSR_COMPETITOR_PARITY.md](EXPLORER_OSR_COMPETITOR_PARITY.md) · `main` **#930** + **#932** · `cursor/explorer-osr-p100-wave10-signoff-7ba5`

Chrome P46 (snapshot parity): [SHELL_CHROME_P46_MERGE.md](SHELL_CHROME_P46_MERGE.md) · `cursor/shell-chrome-p46-s194-7ba5`

Vitrin ürün dalga 11: [VITRIN_PRODUCT_WAVE11.md](VITRIN_PRODUCT_WAVE11.md) · `cursor/vitrin-product-wave11-7ba5`

Chrome P47 (parity dalga işareti): [SHELL_CHROME_P47_MERGE.md](SHELL_CHROME_P47_MERGE.md) · `cursor/shell-chrome-p47-s197-7ba5`

Vitrin ürün dalga 12: [VITRIN_PRODUCT_WAVE12.md](VITRIN_PRODUCT_WAVE12.md) · `cursor/vitrin-product-wave12-7ba5`

Chrome P48 (program dalga işareti): [SHELL_CHROME_P48_MERGE.md](SHELL_CHROME_P48_MERGE.md) · `cursor/shell-chrome-p48-s200-7ba5`

Chrome P49 (program snapshot panel): [SHELL_CHROME_P49_MERGE.md](SHELL_CHROME_P49_MERGE.md) · `cursor/shell-chrome-p49-s203-7ba5`

Chrome P50 (kabuk dalga programı / C2): [SHELL_CHROME_P50_MERGE.md](SHELL_CHROME_P50_MERGE.md) · `cursor/shell-chrome-p50-s206-7ba5`

Vitrin ürün dalga 13: [VITRIN_PRODUCT_WAVE13.md](VITRIN_PRODUCT_WAVE13.md) · `cursor/vitrin-product-wave13-7ba5`

**Durum:** #538 entegrasyon tabanıyla senkron (`mergeable`); CI bitince stack merge.

Stretch PR’lar (#512+) merge hattına **dahil değil**.

## CI (PR’lar)

| Workflow | Tetik | Amaç |
|----------|--------|------|
| `check.yml` | PR → `main`, `cursor/**` (entegrasyon tabanı; açık dal listesi yasak) | `npm run check` |
| `rust.yml` | aynı | format, clippy, test, fuzz, coverage |
| `web-compat.yml` | aynı | E9 fixtures |
| `codeql.yml` / `dependency-audit.yml` | PR + `main` + Pazartesi schedule | SDL B8 |
| `auto-merge-cursor.yml` | `cursor/*` PR | sıra + yeşil check sonrası squash merge |

**auto-merge** kendi kendini required check saymaz; stack beklerken **başarısız sayılmaz**; Actions faturalandırma engeli varken de **başarısız sayılmaz** (uyarı + bekler).

## GitHub Actions faturalandırma

Job’lar ~1–3 sn’de düşüyorsa ve annotation’da *“recent account payments have failed or your spending limit needs to be increased”* görünüyorsa bu **kod hatası değil**. Org → **Billing & plans** / **Spending limit** düzeltildikten sonra eski run’lar kırmızı kalır; PR’da **Re-run all jobs** veya yeni push gerekir.

`verify-merge-deploy-gate.mjs` doğrular: `verify-gha-pr-base-contract.mjs` (main + `cursor/**`); `check` + `deploy` içinde merge kapısı; `auto-merge` stack + billing defer; `release` dispatch. `startup_failure` / `BuildFailed`: [GHA_STARTUP_FAILURE.md](GHA_STARTUP_FAILURE.md).

## Deploy (`main` push)

| Aşama | Workflow | Not |
|-------|----------|-----|
| Doğrulama | `deploy.yml` → `validate` | `verify-merge-deploy-gate.mjs` + `npm run check` |
| Artefakt | `deploy.yml` → `deploy` matrix | staging + production |

Manuel: `workflow_dispatch` + `release.yml` tag / dispatch.

## Yerel kontrol

```bash
node scripts/verify-merge-deploy-gate.mjs
npm run check
```
