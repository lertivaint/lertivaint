# macOS Explorer — operasyon (CPF-0 ship)

**Dalga:** `EXPLORER_SHELL_FIX_WAVE` (`0.0.108-cpf4r4-settings-hub` — CPF-4R-4 ayar hub). CPF-4R-4: `verify-cpf4r4-profiles.mjs`, CPF-5R-3 gömülü izinler: `verify-cpf5r3-security-panel.mjs`.

## Publish → Applications

```bash
git checkout main && git pull origin main
./scripts/mac-sync-main-for-vitrin.sh
bash scripts/mac-vitrin-publish-cef-auto.sh
bash scripts/mac-explorer-install-to-applications.sh   # veya dmg içinden sürükle
bash scripts/cpf0-ship-lock-verify.sh "/Applications/Lertivaint Explorer.app"
```

## Siyah ekran / `renderer exited without navigation_committed`

1. Zombie süreçleri kapat: Activity Monitor → `Lertivaint Explorer` / `Renderer` / `Helper`
2. Persist sıfırla (gerekirse):

```bash
bash scripts/mac-explorer-reset-shell-state.sh
```

3. Teşhis trace:

```bash
LERTIVAINT_EXPLORER_TRACE=1 bash scripts/mac-explorer-launch-trace.sh
```

4. Golden URL (bundled renderer):

```bash
bash scripts/mac-explorer-golden-url-smoke.sh "/Applications/Lertivaint Explorer.app"
```

## Vitrin canlı sürüm

```bash
node scripts/verify-live-vitrin-releases.mjs --quick
```

Vitrin sürümü ile `strings …/Lertivaint\\ Explorer | grep EXPLORER_SHELL_FIX_WAVE` aynı dalga olmalı.

## OSR parity matrisi

```bash
bash scripts/mac-explorer-osr-parity-matrix.sh "/Applications/Lertivaint Explorer.app"
```

İlgili: [COMPETITOR_UX_100_PHASED_PLAN.md](COMPETITOR_UX_100_PHASED_PLAN.md) CPF-0.