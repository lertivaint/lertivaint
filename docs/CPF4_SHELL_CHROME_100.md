# CPF-4 kabuk — Chrome günlük sürücü %100 planı

**Hedef:** Operatör rubriği (`SHELL_DAILY_DRIVER_CHECKLIST.md`) ve CPF-4R kapılarının ötesinde, Chrome masaüstü ile **hissedilen %100** hizalama.

**Ölçek:** `data-cpf4-shell-chrome-100-wave` + `scripts/verify-cpf4-shell-chrome-100-waveN.mjs` + reel rubrik (≥74 → ≥90 → 100).

| Dalga | Odak | Hissedilen kazanç | Verify |
|-------|------|-------------------|--------|
| **W1** | a11y: masaüstünde panel toggle görünür; overflow dar ekranda | +4–6% (a11y) | `verify-cpf4-shell-chrome-100-wave1.mjs` |
| **W2** | Sekme strip micro-UX (hover ×, reorder hissi, grup çizgisi) | +3–4% | `verify-cpf4-shell-chrome-100-wave2.mjs` |
| **W3** | Omnibox öneri / path highlight / entity chip | +4–5% | `verify-cpf4-shell-chrome-100-wave3.mjs` |
| **W4** | Persist / crash restore operatör yeşili | +3–4% | `verify-cpf4-shell-chrome-100-wave4.mjs` |
| **W5** | Profil / ayar derinliği + arama | +5–8% | `verify-cpf4-shell-chrome-100-wave5.mjs` |
| **W6** | Çoklu pencere günlük sürücü resmoke | +4–6% | `verify-cpf4-shell-chrome-100-wave6.mjs` |
| **W7** | İndirme / bookmark saha cilası | +2–3% | `verify-cpf4-shell-chrome-100-wave7.mjs` |
| **W8** | Rubrik kalibrasyon 100 + program kapanış | kapanış | `verify-cpf4-shell-chrome-100-wave8.mjs` |
| **W9** | Ayar kategori derinliği + profil yolu + güvenlik hub | +4–5% (reel) | `verify-cpf4-shell-chrome-100-wave9.mjs` |
| **W10** | Çoklu pencere golden resmoke roster | +4–6% (reel) | `verify-cpf4-shell-chrome-100-wave10.mjs` |
| **W11** | Sekme bağlam menüsü + motion cilası | +3–4% (reel) | `verify-cpf4-shell-chrome-100-wave11.mjs` |
| **W12** | Kenar durum toast + bağlam menü koruması | +2–3% (reel) | `verify-cpf4-shell-chrome-100-wave12.mjs` |
| **W13** | İnce UI cilası (scrim, toolbar, omnibox odak) | +3–4% (reel) | `verify-cpf4-shell-chrome-100-wave13.mjs` |
| **W14** | Reel rubrik 100 + operatör signoff (W1–W13) | kapanış (reel) | `verify-cpf4-shell-chrome-100-wave14.mjs` |
| **W15** | Sekme %100: arama, ses göstergesi, pencereye sürükle, hover önizleme | sekme **%100** | `verify-cpf4-shell-chrome-100-wave15.mjs` |
| **W16** | Omnibox %100: zengin arama, entity/lens, senkron geçmiş derinliği (512) | omnibox **%100** | `verify-cpf4-shell-chrome-100-wave16.mjs` |
| **W17** | Persist/telemetry %100: kill→restore golden, CTA, crash telemetri | persist **%100** | `verify-cpf4-shell-chrome-100-wave17.mjs` |
| **W18** | a11y %100: WCAG AA audit, VoiceOver tour, yan panel bundle, focus-visible haritası | a11y **%100** | `verify-cpf4-shell-chrome-100-wave18.mjs` |
| **W19** | Profil/ayar %100: Chrome ölçeği sync, görünüm (UI scale/tema), tam ayar ağacı (W5/W9) | ayar derinliği **%100** | `verify-cpf4-shell-chrome-100-wave19.mjs` |
| **Visual** | Günlük sürücü görsel parity: açık overflow + chrome://settings benzeri tam sayfa ayarlar (`data-chrome-visual-parity`) | Chrome hissi | `verify-cpf4-chrome-visual-parity-ui.mjs` |
| **W20** | Çoklu pencere %100: sekme↔pencere sürükle, pencere hover önizlemesi (W6/W10 golden) | çoklu pencere **%100** | `verify-cpf4-shell-chrome-100-wave20.mjs` |
| **W21** | İndirme / bookmark %100: Chrome raf derinliği + Firefox çubuğu (CPF-4.3–4.4, W7) | indirme/bookmark **%100** | `verify-cpf4-shell-chrome-100-wave21.mjs` |

**W1 kapanış:**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave1.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w1
```

**W2 kapanış:**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave2.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w2
```

**W3 kapanış:**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave3.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w3
```

**W4 kapanış:**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave4.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w4
```

**W5 kapanış:**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave5.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w5
```

**W6 kapanış:**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave6.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w6
```

**W7 kapanış:**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave7.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w7
```

**W8 kapanış (program):**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave8.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w8
```

**W9 kapanış (ayar derinliği):**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave9.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w9
```

**W10 kapanış (çoklu pencere golden):**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave10.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w10
```

**W11 kapanış (bağlam menü + motion):**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave11.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w11
```

**W12 kapanış (kenar durumlar):**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave12.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w12
```

**W13 kapanış (ince UI cilası):**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave13.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w13
```

**W14 kapanış (reel program signoff):**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave14.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w14
```

**W15 kapanış (sekme gelişmiş parity %100):**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave15.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w15_gate
```

Reel sekme parity göstergesi: HTML `data-cpf4-shell-chrome-tab-advanced-parity-percent` = **100**.

**W16 kapanış (omnibox gelişmiş parity %100):**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave16.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w16_gate
```

Reel omnibox parity göstergesi: HTML `data-cpf4-shell-chrome-omnibox-advanced-parity-percent` = **100**.

**W17 kapanış (persist + session telemetry %100):**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave17.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w17_gate
node scripts/session-kill-restore-smoke.mjs
```

Reel persist parity: HTML `data-cpf4-shell-chrome-session-advanced-parity-percent` = **100**.

**W18 kapanış (a11y gelişmiş parity %100):**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave18.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w18_gate
node scripts/shell-wcag-voiceover-audit.mjs
```

Reel a11y parity: HTML `data-cpf4-shell-chrome-a11y-advanced-parity-percent` = **100**.

**W19 kapanış (profil/ayar gelişmiş parity %100):**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave19.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w19_gate
node scripts/shell-settings-chrome-depth-audit.mjs
```

Reel ayar parity: HTML `data-cpf4-shell-chrome-settings-advanced-parity-percent` = **100**.

**W20 kapanış (çoklu pencere gelişmiş parity %100):**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave20.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w20_gate
node scripts/shell-multi-window-golden-audit.mjs
```

Reel çoklu pencere parity: HTML `data-cpf4-shell-chrome-multi-window-advanced-parity-percent` = **100**.

**W21 kapanış (indirme/bookmark gelişmiş parity %100):**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave21.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w21_gate
node scripts/shell-downloads-bookmarks-field-audit.mjs
```

Reel indirme/bookmark parity: HTML `data-cpf4-shell-chrome-downloads-bookmarks-advanced-parity-percent` = **100**.

**W22 kapanış (core-four felt + golden 8 + ürün cilası):**

```bash
node scripts/verify-cpf4-shell-chrome-100-wave22.mjs
cargo test -p lertiva-shell cpf4_shell_chrome_100_w22_gate
node scripts/verify-cpf4r0-golden-eight.mjs
node scripts/cpf4-shell-core-four-mac-signoff.mjs   # Mac operatör
```

Reel core-four: HTML `data-cpf4-shell-core-four-parity-percent` (sekme/omnibox/persist/a11y W15–W18 advanced ortalaması). W22 ürün: omnibox canlı arama, sekme overflow ipucu, a11y platform matrisi (VoiceOver/NVDA/Orca/Narrator).

**Reel → program-complete zincir (W22 sonrası):**

```bash
node scripts/verify-shell-chrome-program-complete.mjs
cargo test -p lertiva-shell c2_shell_competitor_gate
```

`verify-shell-chrome-program-complete.mjs` artık P50 merge + **wave22 (W1–22)** + `verify-cpf2-cpf3-tab-sync-bridge.mjs` + `verify-c2-shell-competitor.mjs` çalıştırır; `cpf4_shell_chrome_100_real_program_ready()` W22 kapısına bağlıdır.

Hafif repo kapanış (Playwright / W14–W22 yok): `node scripts/verify-shell-chrome-program-repo.mjs` — `mac-explorer-osr-repo-program-closure.sh` ile birlikte; sözleşme `shell-chrome-program-repo-v1`.

**İlgili:** [SHELL_DAILY_DRIVER_CHECKLIST.md](SHELL_DAILY_DRIVER_CHECKLIST.md) · [COMPETITOR_UX_100_PHASED_PLAN.md](COMPETITOR_UX_100_PHASED_PLAN.md) CPF-4.