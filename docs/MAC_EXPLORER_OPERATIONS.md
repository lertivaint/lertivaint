# macOS Explorer — operasyon (CPF-0 ship)

**Dalga (güncel):** `EXPLORER_SHELL_FIX_WAVE` ve `SHELL_UI_MAIN_CACHE_QUERY` — `apps/explorer-desktop/src-tauri/src/lib.rs` ile `ui/index.html` `main.js?v=…` aynı olmalı. Repodan okuma: `node scripts/read-shell-ui-cache-query.mjs`. Eski sabit pin (`0.0.128-…`) yalnızca bazı CPF program verify’lerinde tarihsel referans; saha gerçeği bu dalga dizesidir.

## Faz 0 — field baseline (tek gerçeklik çizgisi)

Her yeni işe başlamadan veya `git pull` sonrası (Rust/UI değiştiyse mutlaka):

```bash
cd ~/lertivaint && git pull origin main
bash scripts/mac-explorer-field-baseline.sh
```

**Çıkış `verdict: ALIGNED`** → repo dalgası, kurulu ikili (`runtime-probe`) ve (varsa) `explorer-osr-last-nav.json` uyumlu.

**`NEED_APPLY_LOCAL_BUILD`** → script değil, motor/UI değiştiyse:

```bash
bash scripts/mac-explorer-apply-local-build.sh
bash scripts/mac-explorer-field-baseline.sh
```

Kopyala-yapıştır: `BEGIN_AGENT_BASELINE_REPORT` … `END_AGENT_BASELINE_REPORT`. Repo kapısı: `node scripts/verify-mac-explorer-field-baseline.mjs`.

**AR-0 mimari & güvenilirlik (tek tur):** dalga + baseline + tab sync SIGNOFF + nav JSON + G1–G6 özeti — Explorer açıkken çalıştırılabilir.

```bash
bash scripts/mac-explorer-intel-ar0-reliability-baseline.sh
# veya: bash scripts/mac-explorer-intel-ar0-reliability-baseline.sh "/Applications/Lertivaint Explorer.app"
```

Kopyala-yapıştır: `BEGIN_AGENT_INTEL_AR0_REPORT` … `END_AGENT_INTEL_AR0_REPORT` · kayıt: `~/Library/Application Support/lertivaint/intel-ar0-reliability-last.json` · repo: `node scripts/verify-mac-explorer-intel-ar0-reliability.mjs`. G4/G5 için `mac-explorer-cold-boot-bundled-smoke.sh` (`cpf1-cold-boot-last.json`) ve `mac-explorer-cpf5-cef-helper-smoke.sh` (`cpf5-cef-helper-smoke-last.json`; helper `exit_code:1` beklenen). **Sıra:** cold-boot Explorer kapalıyken veya **hemen ardından** Explorer’da yeni HTTPS nav + OSR tık — aksi halde `explorer-osr-last-nav.json` `renderer exited` kalır, G1/G2 `nav_not_ok`.

Faz planı (0→9): bu dosyada Faz 0–9; OSR üç katman P0–P23: `docs/osr-three-layer-tab-sync.md`.

**Shell yorumu:** Komut satırının sonuna `# not` eklemeyin — zsh bazen `#`’yi argüman sayar (`app: #`, `NEED_APPLY_LOCAL_BUILD` sahte alarmı). Her komutu **ayrı satırda**, yorumsuz çalıştırın.

## Madde 1 — üç katman %100 (Intel gap kapanışı)

Beş maddelik plan: `docs/MAC_EXPLORER_INTEL_GAP_100.md`. Madde 1, P0–P22 repo zincirini ve saha stamp’lerini tek kapıda toplar.

```bash
node scripts/verify-mac-explorer-madde1-three-layer-100.mjs
bash scripts/mac-explorer-madde1-three-layer-100-field.sh --check --stamp
```

Faz 2 senaryoları **S1–S8** (S8 çoklu pencere). Repo: `verify-mac-explorer-madde1-three-layer-100.mjs` · stamp: `mac-madde1-three-layer-100.ok`.

## Madde 2 — asenkron yarış / P0 %100

Önkoşul: `mac-madde1-three-layer-100.ok`. Deferred navigate, Faz 2 strict tab race, input signoff ve renderer crash triage tek kapıda.

```bash
node scripts/verify-mac-explorer-madde2-tab-race-100.mjs
bash scripts/mac-explorer-madde2-tab-race-100-field.sh --check --stamp
```

Stamp: `mac-madde2-tab-race-100.ok` · plan: `docs/MAC_EXPLORER_INTEL_GAP_100.md` (Madde 2).

## Madde 3 — CPF-3 fluidity truth %100

Önkoşul: `mac-madde2-tab-race-100.ok`. Paste §4 `pct=null` ile saha `fused_hz` aynı dosyada birleşir (dual view).

```bash
bash scripts/mac-explorer-faz4-cpf3-fluidity-field.sh --check --stamp
bash scripts/mac-explorer-madde3-fluidity-truth-100-field.sh --check --stamp
```

Stamp: `mac-madde3-fluidity-truth-100.ok` · tam CPF-3: `mac-explorer-cpf3-field-100-signoff.sh` (R5 JSON fixture — ayrı `*-r5-intel-tier.sh` yok).

## Madde 4 — dağıtım döngüsü %100

Önkoşul: `mac-madde3-fluidity-truth-100.ok`. Faz 0 baseline ALIGNED + apply-local-build yolu.

```bash
bash scripts/mac-explorer-field-baseline.sh
bash scripts/mac-explorer-madde4-distribution-wave-100-field.sh --check --stamp
```

Stamp: `mac-madde4-distribution-wave-100.ok`.

## Intel Madde + Faz sırası

Kurulu stamp dosyalarına göre bir sonraki saha adımı:

```bash
bash scripts/mac-explorer-intel-phase-next.sh
bash scripts/mac-explorer-intel-phase-next.sh --list
```

P4–P6 OSR signoff sonrası tipik sıra: Madde 1–5 stamp → Faz 2–9 (`docs/MAC_EXPLORER_INTEL_GAP_100.md`).

## Madde 5 — nav meta guard (#1354+) %100

Önkoşul: `mac-madde4-distribution-wave-100.ok`. Cross-tab stale input / committed tab meta.

```bash
bash scripts/mac-explorer-osr-input-diagnose.sh
LERTIVAINT_FAZ2_TAB_RACE_STRICT=1 bash scripts/mac-explorer-faz2-tab-race-field.sh --check
bash scripts/mac-explorer-madde5-nav-meta-guard-100-field.sh --check --stamp
```

Stamp: `mac-madde5-nav-meta-guard-100.ok`.

## Faz 1 — verify dalga pini (ürün kapıları)

Güncel saha dalgası `lib.rs` içinden okunur (`scripts/lib/explorer-shell-fix-wave.mjs`). Ürün verify’leri artık sabit `0.0.128-…` ile lib’i kırmamalı.

```bash
cd ~/lertivaint && git pull origin main
node scripts/verify-faz1-shell-wave-pins.mjs
```

Envanter yalnızca raporlar; CPF **program-signoff** verify’leri hâlâ tarihsel pin taşıyabilir. Intel paste §3–§4 kapıları: `verify-cpf4r4-profiles`, `verify-cpf4r5-ui`, `verify-cpf5-sandbox-security`, `verify-cpf6-web-compat`, `verify-cpf5r4-sdl-release`.

## Faz 2 — tab race (üç katman, saha)

Önkoşul: Faz 0 `ALIGNED`, Explorer açık. Ayrıntı: `docs/osr-three-layer-tab-sync.md`.

```bash
cd ~/lertivaint && git pull origin main
bash scripts/mac-explorer-faz2-tab-race-field.sh
# Senaryoları S1→S8 sırayla uygula (S7/S8: sign-off yenileme + çoklu pencere), sonra:
bash scripts/mac-explorer-osr-input-diagnose.sh
bash scripts/mac-explorer-faz2-tab-race-field.sh --check --stamp
```

**`input_wrong_tab` (eski `0.0.178`):** S4 sonrası son tıklama eski sekmede kalır — normal race; `0.0.179+` sign-off yalnızca aktif sekmeye ait input sayar. Yine de S7 ile apply-local-build önerilir.

**`verdict: PASS`** → `field_signoff_ready=true`, deferred nav yok, sync dalgası repo ile uyumlu. İsteğe bağlı stamp: `~/Library/Application Support/lertivaint/mac-faz2-tab-race-field.ok`.

Sıkı kapı: `LERTIVAINT_FAZ2_TAB_RACE_STRICT=1 bash scripts/mac-explorer-faz2-tab-race-field.sh --check`

Repo kapısı: `node scripts/verify-mac-explorer-faz2-tab-race.mjs`

## Faz 3 — UI canvas / SHM görünürlük (Intel chain-only)

Önkoşul: Faz 2 PASS, `google.com` OSR yüklü.

```bash
cd ~/lertivaint && git pull origin main
bash scripts/mac-explorer-faz3-ui-canvas-field.sh
# C1–C4 (C5 isteğe bağlı, Explorer kapalıyken gui smoke), sonra:
bash scripts/mac-explorer-faz3-ui-canvas-field.sh --check --stamp
```

**Intel (`x86_64`):** `surface_visible` false olabilir; `--check` `explorer-osr-last-nav.json` (paint + blank ≤ 0.92) ve `field_signoff_ready` ister. **arm64:** GUI smoke’ta `surface_visible` true beklenir.

İsteğe bağlı C5: `bash scripts/mac-explorer-app-gui-osr-smoke.sh` (Explorer kapalı).

Repo: `node scripts/verify-mac-explorer-faz3-ui-canvas.mjs`

## Faz 4 — CPF-3 fluidity (dual view: paste §4 vs signoff)

Önkoşul: Faz 3 PASS stamp veya manuel C1–C4 tamam.

```bash
bash scripts/mac-explorer-faz4-cpf3-fluidity-field.sh
# F2: Motor OSR canlı + example.com scroll → export (≈2 sn Hz penceresi); kabuk Akıcılık rehberi F1–F4.
bash scripts/mac-explorer-faz4-cpf3-fluidity-field.sh --check --stamp
```

**Dual view:** `mac-explorer-intel-paste-report.sh` §4’te `CPF-3 fluidity: pct=null` günlük (Dock) modda beklenen olabilir; Faz 4 `--check` yalnızca `~/Library/Application Support/lertivaint/cpf3-fluidity-status-last.json` içinde `live_frame_sample_count≥2` ve `fused_hz_estimate≥12` (Intel) ister. Hz ölçümü **aktif HTTPS OSR sekmesinde** yapılır; Akıcılık gömülü sayfasında export tek başına 0 gösterebilir. Export: scroll sırasında Yenile veya kabuk konsol `shell_export_osr_fluidity_status_json`. Tam program: `bash scripts/mac-explorer-cpf3-field-100-signoff.sh`.

Repo: `node scripts/verify-mac-explorer-faz4-cpf3-fluidity.mjs`

## Faz 5 — parity dual (CPF-5 günlük vs terminal %100)

Önkoşul: Faz 4 stamp; `production_sandbox_enabled=False` günlük sürücüde yaygın.

```bash
bash scripts/mac-explorer-intel-paste-report.sh --refresh   # P1: §4 vs §3b dual view
bash scripts/mac-explorer-cpf5-sandbox-field-100-terminal.sh
bash scripts/mac-explorer-faz5-parity-dual-field.sh --check --stamp
```

**Dual view:** Paste §4 `CPF-5: pct=50` (embedded, enforce/seatbelt kapalı) ile §3b `pct=100` signoff kaydı birlikte normal. Faz 5 `--check` terminal export (`cpf5-sandbox-status-last.json` **pct=100**, `production_sandbox`) ve `cpf5-sandbox-field-100-signoff-last.json` (≥95) ister. `verify-cpf5r3-security-panel` dalga pini uyarısı saha smoke’ta atlanabilir (R4 mock smoke OK).

İsteğe bağlı P4: `bash scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh`

Repo: `node scripts/verify-mac-explorer-faz5-parity-dual.mjs`

## Faz 6 — CPF-6…9 parity (paste + CPF-8 signoff)

Önkoşul: Faz 5 stamp. **zsh:** komut satırına `# yorum` ekleme — `unknown file attribute` hatası; her komut ayrı satır.

```bash
bash scripts/mac-explorer-intel-paste-report.sh --refresh
bash scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh   # isteğe bağlı; Explorer kapalı
bash scripts/mac-explorer-faz6-cpf-parity-field.sh --check --stamp
```

**Kapı:** `cpf6/7/9` status **pct=100**; **cpf8** için `cpf8-devtools-field-100-signoff-last.json` **≥95** (günlük export 85% ile birlikte yeterli) veya terminal export **pct=100** `production_gate`. CPF-5 günlük 50% paste sonrası normal (Faz 5 stamp).

Repo: `node scripts/verify-mac-explorer-faz6-cpf-parity.mjs`

## Faz 7 — daily lock (Intel saha 0→7 kapanış)

Önkoşul: Faz 6 stamp; **CPF-8 terminal** `bash scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh` (Explorer kapalı, `target/release/explorer-desktop` ile **pct=100** `production_gate`).

```bash
bash scripts/mac-explorer-field-baseline.sh
bash scripts/mac-explorer-faz7-daily-lock-field.sh --check --stamp
bash scripts/mac-explorer-open-daily-driver.sh
```

**Kapı:** Faz 0 `verdict: ALIGNED`; Faz 2–6 stamp dosyaları; `cpf8-devtools-status-last.json` **pct=100** + `production_gate` (günlük Dock export 85% artık zorunlu değil). `shell-daily-smoke.ok` yoksa yalnızca uyarı.

Kopyala-yapıştır: `BEGIN_AGENT_FAZ7_REPORT` … `END_AGENT_FAZ7_REPORT`. Repo: `node scripts/verify-mac-explorer-faz7-daily-lock.mjs`

## Faz 8 — intel operator autopilot (siyah ekran / motor turu)

Önkoşul: Faz 7 stamp. GUI omnibox/Hub yok — terminal turu:

```bash
bash scripts/mac-explorer-faz8-intel-autopilot-field.sh
bash scripts/mac-explorer-intel-operator-autopilot.sh
bash scripts/mac-explorer-faz8-intel-autopilot-field.sh --check --stamp
bash scripts/mac-explorer-intel-paste-report.sh --refresh
```

**Kapı:** `explorer-osr-last-nav.json` **ok**, dalga repo ile aynı, `shm_blank_ratio≤0.92`; `explorer-osr-smoke-result.json` **ok** (autopilot GUI smoke). İsteğe bağlı: `bash scripts/mac-explorer-intel-operator-autopilot.sh --faz-c` (üretim sandbox dene).

Kopyala-yapıştır: `BEGIN_AGENT_FAZ8_REPORT` … `END_AGENT_FAZ8_REPORT`. Repo: `node scripts/verify-mac-explorer-faz8-intel-autopilot.mjs`

## Faz 9 — intel daily ship gate (günlük kapı turu)

Önkoşul: Faz 8 stamp. Explorer kapalı veya ship gate smoke sonrası kapanmış olabilir:

```bash
bash scripts/mac-explorer-faz9-intel-daily-ship-gate-field.sh
bash scripts/mac-explorer-intel-daily-ship-gate.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-faz9-intel-daily-ship-gate-field.sh --check --stamp
bash scripts/mac-explorer-intel-paste-report.sh --refresh
```

**Kapı:** `verify-cpf0-ship-lock` + OSR program bridge verify’ları; `shell-daily-smoke.ok` + tab sync / üç katman stamp’leri; CPF-5/8 **field-100** signoff JSON (≥100); `explorer-osr-last-nav.json` **ok**. İsteğe bağlı holistik: `mac-explorer-osr-holistic-program-complete.sh --mac-field`.

Kopyala-yapıştır: `BEGIN_AGENT_FAZ9_REPORT` … `END_AGENT_FAZ9_REPORT`. Repo: `node scripts/verify-mac-explorer-faz9-intel-daily-ship-gate.mjs`

## Cursor operatör matrisi (A–E) — repo doğrulama

Tüm yollar main’de; ship sonrası hub’da beş kanal:

| | Kanal | Env (özet) |
|---|--------|------------|
| A | Relay | `LERTIVAINT_CURSOR_AGENT_RELAY_URL` |
| B | GitHub issue | `LERTIVAINT_GITHUB_PAT_FILE`, `LERTIVAINT_CURSOR_AGENT_GITHUB_ISSUE` |
| C | Slack/Linear | `LERTIVAINT_CURSOR_AGENT_WEBHOOK_URL`, `_WEBHOOK_KIND` |
| D | MCP localhost | `LERTIVAINT_CURSOR_MCP_LOCAL_ENABLE` + `node scripts/mcp-local-bridge.mjs` |
| E | Cursor API | `CURSOR_API_KEY` / key file |

```bash
node scripts/verify-shell-cursor-operator-matrix.mjs
```

## Publish → Applications

```bash
git checkout main && git pull origin main
# Aynı satıra `# yorum` yazmayın — git `#` sonrasını ref sanır.
./scripts/mac-sync-main-for-vitrin.sh
bash scripts/mac-vitrin-publish-cef-auto.sh
bash scripts/mac-explorer-install-to-applications.sh   # veya dmg içinden sürükle
bash scripts/cpf0-ship-lock-verify.sh "/Applications/Lertivaint Explorer.app"
```

## Kabuk tazeleme doğrulama (v0.0.33+)

Motor/OSR bundled smoke’ları CEF stage ile geçebilir; kabuk hâlâ **eski gömülü UI** olabilir (`runtime-probe` → `EKSIK wave` / `main.js?v=missing`).

```bash
bash scripts/mac-explorer-runtime-probe.sh "/Applications/Lertivaint Explorer.app"   # pack/ değil; arg zorunlu önerilir
# İğne: cpf2-osr-multi-tab-lvos-v1 · cpf3-fluidity-tab-sync-v1 (CPF-2/CPF-3 program köprüsü)
bash scripts/mac-explorer-quick-strings.sh "/Applications/Lertivaint Explorer.app"
bash scripts/cpf0-ship-lock-verify.sh "/Applications/Lertivaint Explorer.app"
```

## Pre-ship program kapanışı (önerilen)

Tek komut: taze build + OSR/shell repo verify + probe (`cpf0-ship-lock` öncesi):

```bash
git checkout main && git pull origin main
bash scripts/mac-explorer-pre-ship-program-closure.sh "/Applications/Lertivaint Explorer.app"
bash scripts/cpf0-ship-lock-verify.sh "/Applications/Lertivaint Explorer.app"
```

`--skip-build` yalnızca verify + repo zinciri (`.app` zaten güncelse). Saha kapısını aynı turda almak için: `--mac-field` → `mac-explorer-intel-daily-ship-gate.sh` (Faz 9; birkaç dakika). Sonra isteğe bağlı `mac-explorer-faz9-intel-daily-ship-gate-field.sh --check --stamp`. Sözleşme: `mac-explorer-pre-ship-program-closure-v1`.

## OSR repo program kapanışı (cpf0 öncesi)

Adım adım: `bash scripts/mac-explorer-osr-repo-program-closure.sh` — OSR P17–P22 verify + köprü + kabuk repo kapanış + `runtime-probe` / `quick-strings` (`mac-osr-repo-program-closure-v1`).

Kabuk-only: `node scripts/verify-shell-chrome-program-repo.mjs` (`shell-chrome-program-repo-v1`).

Saha (isteğe bağlı): `bash scripts/mac-explorer-osr-holistic-program-complete.sh --mac-field` · sıkı: `LERTIVAINT_OSR_THREE_LAYER_PROGRAM_STRICT=1 bash scripts/mac-explorer-osr-strict-three-layer-gate.sh`. Sözleşme: `mac-osr-repo-program-closure-v1` (`docs/osr-three-layer-tab-sync.md`).

**Geliştirici hub (Ayarlar):** **Ctrl+,** → **Sistem** → **Geliştirici ve operatör ayrıntıları** (ilk kez burada açılır; premium’da kapalıyken Motor/Hub gizli) → **Motor ve güvenlik** → **Developer hub** — parity listesi, **Cursor bundle dışa aktar**, **DevTools saha %**. Terminal yedek: `launchctl setenv LERTIVAINT_SHELL_DEVELOPER_SURFACE 1` → Explorer’ı tamamen kapatıp yeniden aç.

**Runtime diag (önerilen — ship konsoluna yapıştırma yok):**

1. Explorer içinde **⌥⌘I** (veya overflow menü **Hz** / Ayarlar → Kabuk akıcılık diagnostik).
2. **Runtime** — `shell_runtime_diag` + `~/Library/Application Support/lertivaint/explorer-runtime-diag-last.json`
3. **Motor** — `shell_engine_status` (son `last_renderer_nav_error` dahil)
4. **Cursor** — `shell_developer_cursor_bundle` + `~/Library/Application Support/lertivaint/explorer-developer-cursor-bundle-last.json` (parity % + verify komutları — Cloud Agent’a ekleyin)
5. **DevTools saha %** — `shell_devtools_parity_status` + `~/Library/Application Support/lertivaint/cpf8-devtools-status-last.json` (`field_completeness_percent`, `strict`/`gate` için DT-5)

### OSR tab/viewport sign-off (P5 — Intel günlük sürücü)

Sekme–viewport uyumsuzluğu veya `shim_reject: no live browser host` sonrası:

```bash
bash scripts/mac-explorer-apply-local-build.sh
# Explorer: Google OSR tık + iki sekme geçişi
bash scripts/mac-explorer-osr-daily-driver-signoff-chain.sh --mac-field
# Sıkı kapı: --strict
```

Çıktılar: `explorer-osr-tab-sync.json`, `mac-osr-tab-sync-signoff.ok`, `explorer-osr-daily-driver-signoff-last.json` (P6), `explorer-osr-three-layer-program-record-last.json` (P19). Holistik P0–P17: `bash scripts/mac-explorer-osr-three-layer-program-signoff.sh [--mac-field]`. P21 saha zinciri: `bash scripts/mac-explorer-osr-program-signoff-chain.sh --mac-field` (stamp: `mac-osr-three-layer-program-signoff.ok`). P22 kapanış: `bash scripts/mac-explorer-osr-holistic-program-complete.sh [--mac-field]`; sıkı günlük kapı: `LERTIVAINT_OSR_THREE_LAYER_PROGRAM_STRICT=1`. Intel paste (P20): `bash scripts/mac-explorer-intel-paste-report.sh`. Ayrıntı: `docs/osr-three-layer-tab-sync.md`.
6. **Cursor agent** — Geliştirici hub → **Cursor agent başlat** (isteğe bağlı hedef metni). **A)** relay URL veya **E)** doğrudan API anahtarı (aşağıda).
7. **Kopyala** — panoya JSON

### Cursor agent — seçenek A (relay, ship’te API key yok)

```bash
launchctl setenv LERTIVAINT_CURSOR_AGENT_RELAY_URL "https://YOUR-RELAY/v1/cursor-agent"
# İsteğe bağlı relay auth (Cursor key değil):
launchctl setenv LERTIVAINT_CURSOR_RELAY_TOKEN "…"
```

Explorer `POST` gövdesi: `shell-cursor-agent-relay-v1` (`integrations/cursor-agent-relay/README.md`). Yanıt: `agent_url` → tarayıcı açılır.

### Cursor agent — seçenek E (doğrudan API, Mac’te key)

Ship `.app` kabukta ortam değişkeni yoksa doğrudan API başlatılamaz. Bir kez:

```bash
# Terminal — oturum için
export CURSOR_API_KEY="…"
open -a "Lertivaint Explorer"

# Kalıcı (yeniden girişten sonra): dosya yolu
mkdir -p ~/Library/Application\ Support/lertivaint
chmod 600 ~/Library/Application\ Support/lertivaint/.cursor-api-key
# anahtarı dosyaya yazın (tek satır)
launchctl setenv LERTIVAINT_CURSOR_API_KEY_FILE "$HOME/Library/Application Support/lertivaint/.cursor-api-key"
```

İsteğe bağlı: `LERTIVAINT_CURSOR_AGENT_MACHINE` = My Machines worker adı; `LERTIVAINT_CURSOR_AGENT_REPO_URL` / `LERTIVAINT_CURSOR_AGENT_REF` (varsayılan `lertivaint` / `main`). Yerel CLI: `curl https://cursor.com/install | bash` → `agent --version` (sadece preflight; cloud başlatma HTTP API).

Ref: [Cloud Agents API](https://cursor.com/docs/cloud-agent/api/endpoints) · [CLI auth](https://cursor.com/docs/cli/reference/authentication)

### Cursor agent — seçenek B (GitHub issue yorumu)

Özel operatör issue’sına bundle + `@cursor` (Cloud Agent GitHub tetiklemesi). Fine-grained PAT: **Issues** read/write.

```bash
chmod 600 ~/Library/Application\ Support/lertivaint/.github-pat
# PAT tek satır
launchctl setenv LERTIVAINT_GITHUB_PAT_FILE "$HOME/Library/Application Support/lertivaint/.github-pat"
launchctl setenv LERTIVAINT_CURSOR_AGENT_GITHUB_ISSUE "123"   # operatör issue no
# İsteğe bağlı: launchctl setenv LERTIVAINT_CURSOR_AGENT_GITHUB_REPO "lertivaint/lertivaint"
```

Geliştirici hub → **Bundle’ı GitHub issue’a yaz**. Tarayıcıda yorum açılır. Sözleşme: `integrations/cursor-github-issue/README.md`.

### Cursor agent — seçenek C (Slack / Linear webhook)

Takım otomasyonu: Explorer özet + bundle excerpt’i webhook’a POST eder (secrets webhook’ta kalır).

```bash
launchctl setenv LERTIVAINT_CURSOR_AGENT_WEBHOOK_URL "https://hooks.slack.com/services/…"
# veya Linear automation URL
launchctl setenv LERTIVAINT_CURSOR_AGENT_WEBHOOK_KIND "slack"   # slack | linear | generic
# İsteğe bağlı imza:
launchctl setenv LERTIVAINT_CURSOR_WEBHOOK_TOKEN "…"
```

Geliştirici hub → **Slack / Linear’a gönder**. Sözleşme: `integrations/cursor-team-webhook/README.md`.

### Cursor agent — seçenek D (localhost MCP, geliştirici)

Yalnızca loopback HTTP köprüsü; Cloud Agent erişemez.

```bash
launchctl setenv LERTIVAINT_CURSOR_MCP_LOCAL_URL "http://127.0.0.1:9780/lertivaint/explorer-operator"
```

Geliştirici hub → **MCP localhost (geliştirici)**. Sözleşme: `integrations/cursor-mcp-local/README.md`.

Terminal yedek: `bash scripts/mac-explorer-runtime-probe.sh "/Applications/Lertivaint Explorer.app"`

Beklenen: `shell_fix_wave` vitrin/manifest ile aynı; `cef_runtime_ready: true`; `devtools_console_readonly: true`. Probe exit **2** ise üstteki Publish bloğunu tekrarla.

**Web Inspector:** Ağ/DOM için overlay’den **Inspector**. Ship WKWebView’da konsola `invoke` **yapıştırılamaz** (salt okunur). **`⌥⌘F` akıcılık paneli** (⌘F yalnızca sayfa içinde ara) — panelde **Cursor** / **DevTools %** dosyayı `Application Support/lertivaint/` altına yazar.

## Siyah ekran — tek komut triyaj

**Otomatik tur (omnibox / Ayarlar / Hub yok — önerilen):**

```bash
bash scripts/mac-explorer-intel-operator-autopilot.sh
bash scripts/mac-explorer-intel-operator-autopilot.sh --faz-c
```

Motor smoke → persist üretim sandbox → GUI `LERTIVAINT_EXPLORER_OSR_GUI_SMOKE` → `explorer-osr-last-nav.json` → `--export-operator-parity-json`.

**Runbook (Faz 0→7, terminalde tek çıktı):**

```bash
bash scripts/mac-explorer-intel-black-screen-runbook.sh
bash scripts/mac-explorer-intel-black-screen-runbook.sh --autopilot
bash scripts/mac-explorer-intel-black-screen-runbook.sh --pull --smoke --launch
```

```bash
bash scripts/mac-explorer-black-screen-triage.sh
bash scripts/mac-explorer-open-daily-driver.sh   # eski dmg geçişi (yeni build: Dock doğrudan)
```

**Günlük açılış (gömülü imzasız dmg):** `macos_embedded_unsigned_daily_driver` boot’ta üretim sandbox’u kapatır (`LERTIVAINT_PRODUCTION_SANDBOX=0`, enforce seatbelt ile hizalı). macOS `open -a` shell env’i GUI’ye taşımaz; güvenilir yol yeni `explorer-desktop` build’idir.

**Yeni dmg sonrası kapı:** `bash scripts/mac-explorer-intel-daily-ship-gate.sh "/Applications/Lertivaint Explorer.app"` (`verify-cpf0-ship-lock.mjs` + golden limit 3 günlük sürücü smoke + paste; tam `cpf0-ship-lock-verify.sh` CI içindir).

**Inspector konsol (CORS/CSP):** `docs/SHELL_INSPECTOR_CONSOLE.md` — vitrin `fetch` → IPC, NTP srcdoc → `start.html` harici asset.

**P0 kanal etiketi:** Gömülü imzasız `pack/` / vitrin dmg şeritte **Beta (unsigned) · v…** gösterir (`evaluate_release_identity`, `LERTIVAINT_RELEASE_CHANNEL=beta` Info.plist). İmzalı üretim build’de şerit **Premium** ve kanal `stable` (ileride `sign-macos-artifact.sh`). `git pull` sonrası `apply-local-build` kaynak dosyalar pack ikilisinden yeniyse `cargo build --release -p explorer-desktop` çalıştırır (`LERTIVAINT_APPLY_REBUILD=0` ile kapatılır).

| SONUÇ | Anlam |
|-------|--------|
| `A_enforce_renderer_death` | Üretim enforce, seatbelt yok → child ölür |
| `GREEN_motor_ok` | `ok:true`, kare + düşük `shm_blank_ratio` |
| `B_motor_ok_canvas_black` | `ok:true` ama canvas siyah → present/pump |
| `B_blank_shm_frame` | Boş SHM karesi |

## Siyah ekran / `renderer exited without navigation_committed`

Tek rapor (triage + sandbox JSON + arama verify):

```bash
bash scripts/mac-explorer-operator-health.sh "/Applications/Lertivaint Explorer.app"
```

1. Zombie süreçleri kapat: Activity Monitor → `Lertivaint Explorer` / `Renderer` / `Helper`
2. Persist + **CEF motor önbelleği** sıfırla (açılışta google.com bile siyahsa önce bunu):

```bash
LERTIVAINT_RESET_CEF=1 bash scripts/mac-explorer-reset-shell-state.sh
# veya el ile (Explorer kapalıyken):
rm -rf "$HOME/Library/Application Support/lertivaint/cef" \
       "$HOME/Library/Application Support/lertivaint/cef-recover"
```

Golden smoke geçip GUI düşükse tipik neden: smoke `LERTIVAINT_SANDBOX_ENFORCE=0` ile koşar; gömülü dmg’de üretim sandbox açıkken `LERTIVAINT_MACOS_SEATBELT_RENDERER=0` (beta imzasız) kalırsa eski kabuk renderer’a **enforce-on / seatbelt-off** verir → `renderer exited without navigation_committed` + siyah canvas; `explorer-osr-last-nav.json` `frame_width: 0`. Düzeltme: child enforce yalnızca seatbelt opt-in ile (`macos_cef_child_sandbox_enforce`); SF-2 sync + boot `align_macos_embedded_child_sandbox_env`. Seatbelt saha: `LERTIVAINT_MACOS_SEATBELT_RENDERER=1` (R5 smoke).

İkinci neden: smoke **taze** `LERTIVAINT_CEF_USER_DATA` kullanır; GUI `…/lertivaint/cef` paylaşır — bozuk profil. Kabuk ardışık `NoReply` sonrası `cef-recover` (`navigate_tab cef-user-data-recover` trace).

**Omnibox dolu, canvas siyah (Intel CPU-OSR):** İlk LVOS karesi çoğu zaman siyahtır (`blank_ratio>0.92`). Kabuk artık siyah kareyi “bitti” saymaz (`cpf3-osr-black-frame-pump-v1`): `paint_tick` (meta temizlense bile) + `kickOsrPaintBurst` + `navPending` pompası gerçek içerik gelene kadar sürer; ~8s sonra otomatik `refresh_tab` + yeniden burst. Hâlâ siyahsa yukarıdaki CEF reset + `bash scripts/mac-explorer-black-viewport-report.sh`.

**Kabuk boot (Faz 4):** `shellBootComplete` yalnızca bootstrap IIFE sonunda (`cpf4-shell-boot-chain-v1`); CEF snapshot için watchdog 120s (`bootWatchdogMaxMs`).

**Sandbox (Faz 5):** Boot sonrası parity dataset (`cpf5-shell-boot-parity-v1`). Ayarlar → Motor: tüketici modda CEF helper / program / teknik satırları gizli (`cpf5-sandbox-consumer-surface-v1`); üretim sandbox toggle ve enforce/seatbelt özeti görünür.

**Web uyumluluk (Faz 6):** Boot parity (`cpf6-shell-boot-parity-v1`). Ayarlar → Motor: tüketici modda yalnızca katman + golden + üretim kapısı (`cpf6-web-compat-consumer-surface-v1`); WPT/golden-50/kırılma satırları operatör diagnostikte.

**Uzantılar (Faz 7):** Boot parity (`cpf7-shell-boot-parity-v1`). Tüketici modda katman + golden + MV3 + üretim kapısı (`cpf7-extensions-consumer-surface-v1`); sideload/B10 saha ve `extensions-technical` operatör diagnostikte.

**DevTools (Faz 8):** Boot parity (`cpf8-shell-boot-parity-v1`). Tüketici modda katman + localhost + üretim + güvenlik ürünü (`cpf8-devtools-consumer-surface-v1`); B11/E11/Elements/PML ve `devtools-technical` operatör diagnostikte.

**Sync/PWA (Faz 9):** Boot parity (`cpf9-shell-boot-parity-v1`). Tüketici modda katman + yerel-önce + PWA + üretim kapısı (`cpf9-sync-consumer-surface-v1`); B13 round-trip ve `sync-technical` operatör diagnostikte.

**Dağıtım (Faz 10):** Boot parity (`cpf10-shell-boot-parity-v1`). Tüketici modda kanal + vitrin + updater + üretim kapısı (`cpf10-distribution-consumer-surface-v1`); manifest/matris ve `distribution-technical` operatör diagnostikte.

**Lertiva (Faz 11):** Boot parity (`cpf11-shell-boot-parity-v1`). Tüketici modda katman + Zip/Arc/Page + üretim kapısı (`cpf11-lertiva-consumer-surface-v1`); presign/auth/deeplink ve `lertiva-technical` operatör diagnostikte.

**Mobil (Faz 12):** Boot parity (`cpf12-shell-boot-parity-v1`). Tüketici modda katman + MVP platform + üretim kapısı (`cpf12-mobile-consumer-surface-v1`); APK/iOS/sync satırları ve `mobile-technical` operatör diagnostikte.

**CPF tüketici yüzey programı (CPF-4 ürün + CPF-5…12):** Boot sonrası `cpf-consumer-surface-boot-v1` (tüm `cpf5`…`cpf12-shell-boot-parity-v1` + `cpf4-shell-boot-chain-v1`). IPC: `shell_cpf_consumer_surface_parity_status` · verify: `node scripts/verify-cpf-consumer-surface-program.mjs` · kontrat: `cpf-consumer-surface-program-v1`.

**OSR (Faz 2) + akıcılık (Faz 3):** Soğuk açılışta debounced viewport sync ve wheel coalesce boot sonrasına ertelenir (`cpf2-osr-boot-viewport-defer-v1`, `cpf3-fluidity-boot-paint-defer-v1`). Resize/DPR matrisi:

```bash
bash scripts/mac-explorer-osr-parity-matrix.sh "/Applications/Lertivaint Explorer.app"
```

3. Teşhis trace:

```bash
LERTIVAINT_EXPLORER_TRACE=1 bash scripts/mac-explorer-launch-trace.sh
```

4. **CPF-1 motor Faz 0** (ship kilidi — Madde 4 stamp sonrası; `cpf1-motor-faz0-v1`):

```bash
bash scripts/mac-explorer-cpf1-motor-faz0-field.sh --check --stamp
```

Önkoşul: `mac-madde4-distribution-wave-100.ok` · baseline **ALIGNED** · bundled `example.com`. İsteğe bağlı aynı oturumda golden 50: `LERTIVAINT_CPF1_FAZ0_GOLDEN=1`.

5. Golden URL (bundled renderer) — **Explorer tamamen kapalıyken** (`⌘Q`); açıkken smoke ikinci CEF motoru başlatır → GUI’de `renderer exited without navigation_committed`. Smoke artık **exit 8** ile durur (`mac-explorer-smoke-preflight.sh`); zorunlu bypass: `LERTIVAINT_ALLOW_CONCURRENT_SMOKE=1`. (Motor **Faz 1** / CPF-1R-1.)

```bash
bash scripts/mac-explorer-golden-url-smoke.sh "/Applications/Lertivaint Explorer.app"
```

6. Motor çoklu sekme mock (CPF-1R-4):

```bash
bash scripts/mac-explorer-bundled-renderer-multi-tab-smoke.sh "/Applications/Lertivaint Explorer.app"
```

7. Motor soğuk boot (CPF-1R-2, taze CEF profili × N):

```bash
bash scripts/mac-explorer-cold-boot-bundled-smoke.sh "/Applications/Lertivaint Explorer.app"
LERTIVAINT_COLD_BOOT_TRIES=10 bash scripts/mac-explorer-cold-boot-bundled-smoke.sh "/Applications/Lertivaint Explorer.app"
```

8. Motor Big Sur stabilite (CPF-1R-5, ICU + Helper + bundled nav):

```bash
bash scripts/mac-explorer-cef-big-sur-stability-smoke.sh "/Applications/Lertivaint Explorer.app"
```

Intel Big Sur (Playwright waiver): `bash scripts/mac-explorer-preflight-big-sur-skip.sh`

9. Motor bellek / helper tavanı (CPF-1R-6):

```bash
bash scripts/mac-explorer-cef-motor-memory-soak-smoke.sh "/Applications/Lertivaint Explorer.app"
LERTIVAINT_CPF1_GOLDEN_NAV_LIMIT=50 bash scripts/mac-explorer-cef-motor-memory-soak-smoke.sh "/Applications/Lertivaint Explorer.app"
```

Zombie helper: `bash scripts/mac-explorer-reset-shell-state.sh`

10. Motor uzun oturum (CPF-1R-7, 4×50 golden → stamp):

```bash
bash scripts/mac-explorer-cef-motor-long-session-smoke.sh "/Applications/Lertivaint Explorer.app"
cat ~/Library/Application\ Support/lertivaint/cef-motor-long-session.ok
```

11. Motor program kapanış (CPF-1R-10, R-2…R-9 + C3 repo zinciri):

```bash
node scripts/verify-cpf1-cef-motor-100-program-complete.mjs
```

11. Platform parity mock (CPF-1R-8/R-9, Mac operatör):

```bash
bash scripts/run-cef-windows-native-smoke.sh
bash scripts/run-cef-linux-native-smoke.sh
```

12. OSR program dalgaları (CPF-2R, repo zincir):

```bash
node scripts/verify-cpf2-osr-100-r0.mjs
node scripts/verify-cpf2-osr-100-r1.mjs
node scripts/verify-cpf2-osr-100-r2.mjs
bash scripts/mac-explorer-osr-resize-ghost-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-osr-dpr-stress-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-osr-intel-lvos-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-osr-arm64-compositor-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-osr-multi-tab-lvos-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-osr-windows-beta-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-osr-linux-wired-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-osr-platform-roster-smoke.sh "/Applications/Lertivaint Explorer.app"
node scripts/verify-cpf2-osr-100-program-complete.mjs
bash scripts/mac-explorer-osr-program-complete-smoke.sh "/Applications/Lertivaint Explorer.app"
node scripts/verify-cpf3-fluidity-100-r0.mjs
node scripts/verify-cpf3-fluidity-100-r1.mjs
node scripts/verify-cpf3-fluidity-100-r2.mjs
bash scripts/mac-explorer-osr-fluidity-hz-jank-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-osr-scroll-jank-smoke.sh
node scripts/verify-cpf3-fluidity-100-r3.mjs
bash scripts/mac-explorer-osr-arm64-fluidity-present-smoke.sh
node scripts/verify-cpf3-fluidity-100-r4.mjs
bash scripts/mac-explorer-osr-fluidity-competitor-baseline-smoke.sh "/Applications/Lertivaint Explorer.app"
node scripts/verify-cpf3-fluidity-100-r5.mjs
bash scripts/mac-explorer-osr-spa-scroll-golden-smoke.sh "/Applications/Lertivaint Explorer.app"
node scripts/verify-cpf3-fluidity-100-program-complete.mjs
bash scripts/mac-explorer-osr-fluidity-program-complete-smoke.sh
```

## CPF-2/3 Intel saha — OSR + akıcılık (Big Sur x86_64)

Kısa zincir (CPF-7 öncesi motor/OSR his doğrulaması):

```bash
bash scripts/mac-explorer-osr-parity-matrix.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-osr-scroll-jank-smoke.sh
node scripts/verify-cpf3-fluidity-100-program-complete.mjs
bash scripts/mac-explorer-cpf3-field-100-signoff.sh "/Applications/Lertivaint Explorer.app"
# Repo-only (CI): node scripts/verify-cpf3-field-100-signoff.mjs
```

Beklenen: `p100_asserts` beşli OK; `verify-cpf3-fluidity-100-program-complete: ok`; `verify-cpf3-field-100-signoff: ok`; signoff → `cpf3-fluidity-field-100-signoff-last.json`. x86_64’te `mac-explorer-app-gui-osr-smoke` atlanır (arm64 zorunlu).

Ship zinciri (`cpf0-ship-lock-verify.sh`) önce `verify-shell-cursor-operator-matrix.mjs` çalıştırır (A–E hub). OSR tab/viewport programı (P7): aynı script içinde `verify-mac-osr-*-signoff.mjs` trio + `verify-mac-osr-ship-lock-integration.mjs`; CPF-2/CPF-3 sekme köprüsü: `verify-cpf2-cpf3-tab-sync-bridge.mjs`; P22 sıkı repo kapısı: `verify-mac-osr-strict-three-layer-gate.mjs`. Mac saha `bash scripts/mac-explorer-osr-daily-driver-signoff-chain.sh --mac-field`.

## CPF-7 uzantılar (Intel, Playwright waiver)

**Kontrat:** `cpf7-intel-field-signoff-v1` · zincir: `cpf7-intel-field-chain-v1` · IPC: `shell_cpf7_intel_field_signoff_parity_status` · üst kapı: `cpf6-intel-field-signoff-v1` + uzantılar saha + CPF7R-7.

Intel daily / saha zinciri (CPF-6 sonrası, EX-0 plan + R0…R6):

```bash
bash scripts/mac-explorer-cpf6-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-cpf7-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
# veya tek repo kapısı: node scripts/verify-cpf7-intel-field-signoff.mjs
```

Repo only:

```bash
node scripts/verify-cpf7-intel-field-signoff.mjs
node scripts/verify-cpf7-intel-field-chain.mjs
```

Program verify (R0…R7):

```bash
node scripts/verify-cpf7-extensions.mjs
node scripts/verify-cpf7-extensions-mv3.mjs
node scripts/verify-cpf7r0-reference-catalog.mjs
node scripts/verify-cpf7r1-runtime-host-smoke.mjs
node scripts/verify-cpf7r2-sideload-signature.mjs
node scripts/verify-cpf7r3-golden-green.mjs
node scripts/verify-cpf7r7-program-signoff.mjs
```

R2 runtime host saha: `bash scripts/mac-explorer-cpf7-runtime-host-field-smoke.sh "/Applications/Lertivaint Explorer.app"` → `cpf7-runtime-host-field-last.json`.

R3 sideload saha: `bash scripts/mac-explorer-cpf7-sideload-field-smoke.sh` → `cpf7-sideload-field-last.json`.

R4 golden yeşil saha: `bash scripts/mac-explorer-cpf7-golden-green-field-smoke.sh` → `cpf7-golden-green-field-last.json`.

R6 program kapanış: `bash scripts/mac-explorer-cpf7-extensions-program-r6-signoff.sh` → `cpf7-extensions-program-signoff-last.json`.

## CPF-8 DevTools (Intel daily + repo)

**DT-1 tek komut** (`cpf8-devtools-dt1-chain-v1`):

```bash
bash scripts/mac-explorer-cpf8-dt1-devtools-chain.sh
bash scripts/mac-explorer-cpf8-dt1-devtools-chain.sh --mac-smoke "/Applications/Lertivaint Explorer.app"
```

**DT-2 B11** (`cpf8-devtools-dt2-chain-v1`) — Explorer’da DevTools opt-in + **Sağlık kontrolü**, sonra:

```bash
bash scripts/mac-explorer-cpf8-dt2-b11-chain.sh
bash scripts/mac-explorer-cpf8-dt2-b11-chain.sh --mac-smoke "/Applications/Lertivaint Explorer.app"
```

**DT-3 E11** (`cpf8-devtools-dt3-chain-v1`) — DevTools açık + `e11=1` motor satırı; Chrome ile inspect fixture:

```bash
bash scripts/mac-explorer-cpf8-dt3-e11-chain.sh
bash scripts/mac-explorer-cpf8-dt3-e11-chain.sh --mac-smoke "/Applications/Lertivaint Explorer.app"
```

**DT-4 C11** (`cpf8-devtools-dt4-chain-v1`) — competitor bundle + `c11=1` motor satırı:

```bash
bash scripts/mac-explorer-cpf8-dt4-c11-chain.sh
bash scripts/mac-explorer-cpf8-dt4-c11-chain.sh --mac-smoke "/Applications/Lertivaint Explorer.app"
```

**DT-5 üretim kapısı** (`cpf8-devtools-dt5-chain-v1`) — DevTools opt-in + `dt5=1`; tam strict: `LERTIVAINT_DEVTOOLS_STRICT=1`:

```bash
bash scripts/mac-explorer-cpf8-dt5-production-gate-chain.sh
CPF8_PRODUCTION_GATE_FIELD_FULL=1 bash scripts/mac-explorer-cpf8-dt5-production-gate-chain.sh --mac-smoke "/Applications/Lertivaint Explorer.app"
```

**DT-6 saha %100** (`cpf8-devtools-dt6-chain-v1`) — önce hub veya Inspector’dan `shell_export_devtools_parity_status_json`, sonra:

```bash
bash scripts/mac-explorer-cpf8-dt6-field-100-chain.sh
bash scripts/mac-explorer-cpf8-dt6-field-100-chain.sh --mac-smoke "/Applications/Lertivaint Explorer.app"

**DT-6.4 terminal %100 (Hub yok):**

```bash
eval "$(bash scripts/mac-explorer-build-headless-export-binary.sh)"
bash scripts/mac-explorer-cpf8-devtools-field-100-terminal.sh
bash scripts/mac-explorer-intel-paste-report.sh --refresh --devtools
```
```

Beklenen: `cpf8-devtools-field-100-signoff-last.json`, motor satırı `dt6=1` ve `field>=95`.

Geliştirici hub → **DevTools saha dışa aktar** (Ayarlar) — `cpf8-devtools-status-last.json`.

**Kontrat:** `cpf8-intel-field-signoff-v1` · zincir: `cpf8-intel-field-chain-v1` · IPC: `shell_cpf8_intel_field_signoff_parity_status` · üst kapı: `cpf7-intel-field-signoff-v1` + DevTools saha + CPF8R-7.

Intel daily / saha zinciri (CPF-7 sonrası, DT-0 plan + R0…R6):

```bash
bash scripts/mac-explorer-cpf7-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-cpf8-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
# veya tek repo kapısı: node scripts/verify-cpf8-intel-field-signoff.mjs
```

Repo only:

```bash
node scripts/verify-cpf8-intel-field-signoff.mjs
node scripts/verify-cpf8-intel-field-chain.mjs
```

**R0 saha export:** `shell_export_devtools_parity_status_json` → `cpf8-devtools-status-last.json`.

**Terminalden export (UI tıklaması yok)** — güncel binary ile:

```bash
# Tercih: Explorer kapalıyken (Hz/hub gerekmez)
osascript -e 'quit app "Lertivaint Explorer"' 2>/dev/null || true
bash scripts/mac-explorer-export-operator-parity-json.sh
```

Alternatif açılış export: `bash scripts/mac-explorer-operator-export-on-boot.sh` (`LERTIVAINT_OPERATOR_EXPORT_ON_BOOT=1`).

Gömülü UI doğrulama: `bash scripts/mac-explorer-quick-strings.sh "/Applications/Lertivaint Explorer.app"`.

R2 B11 saha: `bash scripts/mac-explorer-cpf8-b11-field-smoke.sh` → `cpf8-b11-field-last.json`.

R3 E11 saha: `bash scripts/mac-explorer-cpf8-e11-field-smoke.sh` → `cpf8-e11-field-last.json`.

R4 C11 saha: `bash scripts/mac-explorer-cpf8-c11-field-smoke.sh` → `cpf8-c11-field-last.json`.

R5 üretim kapısı saha: `bash scripts/mac-explorer-cpf8-production-gate-field-smoke.sh` → `cpf8-production-gate-field-last.json`.

R6 program kapanış: `bash scripts/mac-explorer-cpf8-devtools-program-r6-signoff.sh` → `cpf8-devtools-program-signoff-last.json`.

```bash
node scripts/verify-cpf8-devtools.mjs
node scripts/verify-cpf8-devtools-r0-baseline.mjs
node scripts/verify-cpf8r0-devtools-catalog.mjs
node scripts/verify-cpf8r7-program-signoff.mjs
```

Kabuk tazeleme sonrası saha: ayarlardan DevTools opt-in → localhost port smoke (`verify-b11-devtools-smoke`).

## CPF-9 Sync / PWA (Intel daily + repo)

**Kontrat:** `cpf9-intel-field-signoff-v1` · zincir: `cpf9-intel-field-chain-v1` · IPC: `shell_cpf9_intel_field_signoff_parity_status` · üst kapı: `cpf8-intel-field-signoff-v1` + Sync/PWA saha + CPF9R-7.

Intel daily / saha zinciri (CPF-8 sonrası, SP-0 plan + SP-2…SP-6):

```bash
bash scripts/mac-explorer-cpf8-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-cpf9-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
# veya tek repo kapısı: node scripts/verify-cpf9-intel-field-signoff.mjs
```

Repo only:

```bash
node scripts/verify-cpf9-intel-field-signoff.mjs
node scripts/verify-cpf9-intel-field-chain.mjs
```

**R0 saha export:** `shell_export_sync_pwa_parity_status_json` → `cpf9-sync-status-last.json`.

SP-2 B13 saha: `bash scripts/mac-explorer-cpf9-b13-field-smoke.sh` → `cpf9-b13-field-last.json`.

SP-3 PWA saha: `bash scripts/mac-explorer-cpf9-pwa-field-smoke.sh` → `cpf9-pwa-field-last.json`.

SP-4 C13 saha: `bash scripts/mac-explorer-cpf9-c13-field-smoke.sh` → `cpf9-c13-field-last.json`.

SP-5 üretim kapısı saha: `bash scripts/mac-explorer-cpf9-production-gate-field-smoke.sh` → `cpf9-production-gate-field-last.json`.

SP-6 saha %100: `bash scripts/mac-explorer-cpf9-sync-field-100-signoff.sh` → `cpf9-sync-field-100-signoff-last.json`.

```bash
node scripts/verify-cpf9-sync-pwa.mjs
node scripts/verify-cpf9r7-program-signoff.mjs
```

## CPF-10 Dağıtım (Intel daily + repo)

**Kontrat:** `cpf10-intel-field-signoff-v1` · zincir: `cpf10-intel-field-chain-v1` · IPC: `shell_cpf10_intel_field_signoff_parity_status` · üst kapı: `cpf9-intel-field-signoff-v1` + dağıtım saha + CPF10R-7.

Intel daily / saha zinciri (CPF-9 sonrası, vitrin + C7/B7 program):

```bash
bash scripts/mac-explorer-cpf9-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-cpf10-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
# veya tek repo kapısı: node scripts/verify-cpf10-intel-field-signoff.mjs
```

Repo only:

```bash
node scripts/verify-cpf10-intel-field-signoff.mjs
node scripts/verify-cpf10-intel-field-chain.mjs
```

Mac (`.app` gerekli): `run-distribution-product-smoke.sh` + `dry-run-updater-staging.mjs` (smoke içinde).

```bash
node scripts/verify-cpf10-distribution.mjs
node scripts/verify-cpf10r7-program-signoff.mjs
node scripts/verify-e7-distribution.mjs
```

## CPF-11 Lertiva (Intel daily + repo)

**Kontrat:** `cpf11-intel-field-signoff-v1` · zincir: `cpf11-intel-field-chain-v1` · IPC: `shell_cpf11_intel_field_signoff_parity_status` · üst kapı: `cpf10-intel-field-signoff-v1` + Lertiva saha + CPF11R-7.

Intel daily / saha zinciri (CPF-10 sonrası, C6/B6 + Zip/Arc/Page):

```bash
bash scripts/mac-explorer-cpf10-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-cpf11-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
# veya tek repo kapısı: node scripts/verify-cpf11-intel-field-signoff.mjs
```

Repo only:

```bash
node scripts/verify-cpf11-intel-field-signoff.mjs
node scripts/verify-cpf11-intel-field-chain.mjs
```

Mac (`.app` gerekli): `run-lertiva-roundtrip-smoke.sh` (smoke içinde).

```bash
node scripts/verify-cpf11-lertiva-integration.mjs
node scripts/verify-cpf11r7-program-signoff.mjs
```

## CPF-12 Mobil (Intel daily + repo — program 1…12 kapanış)

**Kontrat:** `cpf12-intel-field-signoff-v1` · zincir: `cpf12-intel-field-chain-v1` · IPC: `shell_cpf12_intel_field_signoff_parity_status` · üst kapı: `cpf11-intel-field-signoff-v1` + mobil saha + CPF12R-7.

Intel daily / saha zinciri (CPF-11 sonrası, C12/B12 ship):

```bash
bash scripts/mac-explorer-cpf11-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-cpf12-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
# veya tek repo kapısı: node scripts/verify-cpf12-intel-field-signoff.mjs
```

**Tam Intel zincir (repo):** `node scripts/verify-cpf12-intel-field-signoff.mjs` (CPF-3…12 dahil).

Repo only:

```bash
node scripts/verify-cpf12-intel-field-signoff.mjs
node scripts/verify-cpf12-intel-field-chain.mjs
```

Mac (`.app` gerekli): `run-mobile-product-smoke.sh` (smoke içinde).

```bash
node scripts/verify-cpf12-mobile.mjs
node scripts/verify-cpf12r7-program-signoff.mjs
```

## CPF Intel program kapanışı (CPF-3…12 + PROGRAM-R-7)

**Kontrat:** `cpf-intel-field-program-chain-v1` · IPC: `shell_cpf_intel_field_program_parity_status` · üst kapı: `cpf-intel-field-program-signoff-v1` (tüketici yüzey programı + CPF-12 Intel + PROGRAM-R-7).

**Tam repo kapısı (uzun):**

```bash
node scripts/verify-cpf-intel-field-program-signoff.mjs
```

Mac operatör (repo + `.app` kontrolü):

```bash
bash scripts/mac-explorer-cpf-intel-field-program-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
```

`cpf0-ship-lock-verify.sh` her ship’te **hızlı** `verify-cpf-intel-field-program-chain.mjs` çalıştırır (tam Intel zincirini tekrarlamaz).

```bash
node scripts/verify-cpf-intel-field-program-chain.mjs
node scripts/verify-cpfprogramr7-program-signoff.mjs
```

## Shell Intel program kapanışı (CPF Intel + kabuk C2→B2)

**Kontrat:** `shell-intel-field-program-chain-v1` · IPC: `shell_intel_field_program_parity_status` · üst kapı: `shell-intel-field-program-signoff-v1` (CPF Intel saha programı + kabuk C2→B2 stack).

**Tam repo kapısı (uzun — CPF Intel zinciri + kabuk program verify):**

```bash
node scripts/verify-shell-intel-field-program-signoff.mjs
```

Mac operatör (repo + `.app` kontrolü):

```bash
bash scripts/mac-explorer-shell-intel-field-program-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
```

`cpf0-ship-lock-verify.sh` her ship’te **hızlı** `verify-shell-intel-field-program-chain.mjs` çalıştırır (tam Shell Intel zincirini tekrarlamaz).

```bash
node scripts/verify-shell-intel-field-program-chain.mjs
```

## Intel saha suite (tek terminal + işaretleme)

**Kontrat:** `intel-field-saha-suite-v1` — kayıt: `~/Library/Application Support/lertivaint/intel-field-saha-suite-last.json` · IPC: `shell_intel_field_saha_suite_parity_status` · repo kapısı: `node scripts/verify-intel-field-saha-suite.mjs`

```bash
# Repo (hızlı — ship zincirleri + operator matrix)
bash scripts/mac-explorer-intel-field-saha-suite.sh --fast

# Tam repo kapısı (uzun)
bash scripts/mac-explorer-intel-field-saha-suite.sh --full

# Mac .app ile tüm Intel saha smokeleri
bash scripts/mac-explorer-intel-field-saha-suite.sh --mac "/Applications/Lertivaint Explorer.app"

# Tam repo + Mac smokeler (tek sefer, .app gerekli)
bash scripts/mac-explorer-intel-field-saha-suite.sh --all "/Applications/Lertivaint Explorer.app"
```

**GitHub Actions (macOS runner):** Actions → `intel-field-saha-suite` → `workflow_dispatch` → `mode=all` (PR merge sonrası veya workflow dalında).

**Yerel Mac worker (önerilen tam saha):** `docs/MAC_WORKER_SETUP.md` — `agent worker start` sonrası cloud agent bu Mac’te `--all` çalıştırabilir.

## CPF-4 kabuk (Intel günlük sürücü)

**Kontrat:** `cpf4-intel-field-signoff-v1` · zincir: `cpf4-intel-field-chain-v1` · IPC: `shell_cpf4_intel_field_signoff_parity_status` · üst kapı: `intel-field-saha-suite-v1` + CPF-3 saha signoff.

CPF-3 saha signoff sonrası:

```bash
node scripts/verify-cpf3-field-100-signoff.mjs
bash scripts/mac-explorer-cpf4-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
# veya tek repo kapısı: node scripts/verify-cpf4-intel-field-signoff.mjs
```

Kayıt: günlük golden smoke + `SHELL_DAILY_DRIVER_CHECKLIST` rubrik ≥74.

## CPF-5 sandbox (Intel günlük sürücü, CPF-4 sonrası)

**Kontrat:** `cpf5-intel-field-signoff-v1` · zincir: `cpf5-intel-field-chain-v1` · IPC: `shell_cpf5_intel_field_signoff_parity_status` · üst kapı: `cpf4-intel-field-signoff-v1` + sandbox saha + CPF5R-7.

```bash
git pull origin main   # #1062+ (kill-restore env lock deadlock düzeltmesi)
bash scripts/mac-explorer-cpf4-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-cpf5-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
# veya tek repo kapısı: node scripts/verify-cpf5-intel-field-signoff.mjs
```

Repo kapısı CPF-4 intel field verify’ı içerir; Mac smokes sonrası `cpf5-sandbox-field-100-signoff-last.json`.

R2 helper saha (tek başına): `bash scripts/mac-explorer-cpf5-cef-helper-smoke.sh "/Applications/Lertivaint Explorer.app"` → `~/Library/Application Support/lertivaint/cpf5-cef-helper-smoke-last.json`.

R3 site isolation: `bash scripts/mac-explorer-cpf5-site-isolation-smoke.sh "/Applications/Lertivaint Explorer.app"`; günlük shell’de `active_site_slots` ≥ 2 için `example.com` + `iana.org` gibi iki origin sekmesi.

R4 güvenlik paneli: `bash scripts/mac-explorer-cpf5-security-panel-field-smoke.sh` → `cpf5-security-panel-smoke-last.json`; günlük ⋮ → Site izinleri + Ayarlar izin satırları.

R5 seatbelt: `bash scripts/mac-explorer-cpf5-seatbelt-field-smoke.sh` → `cpf5-seatbelt-smoke-last.json`; opt-in saha: `LERTIVAINT_MACOS_SEATBELT_RENDERER=1` + `LERTIVAINT_SANDBOX_ENFORCE=1`.

R6 program kapanış: `bash scripts/mac-explorer-cpf5-sandbox-program-r6-signoff.sh` → `cpf5-sandbox-program-signoff-last.json`; repo: `node scripts/verify-cpf5-sandbox-r6-program-signoff.mjs`.

R8 saha %100: önce `shell_export_sandbox_parity_status_json`, sonra `bash scripts/mac-explorer-cpf5-sandbox-field-100-signoff.sh` → `cpf5-sandbox-field-100-signoff-last.json`; repo: `node scripts/verify-cpf5-sandbox-sf6-field-100-signoff.mjs`.

Tek komut repo: `node scripts/verify-cpf5-sandbox-security.mjs` (SF-0…SF-6 + R0–R7 zinciri).

CPF-6 web uyumluluk (Intel, CPF-5 signoff sonrası):

**Kontrat:** `cpf6-intel-field-signoff-v1` · zincir: `cpf6-intel-field-chain-v1` · IPC: `shell_cpf6_intel_field_signoff_parity_status` · üst kapı: `cpf5-intel-field-signoff-v1` + web compat saha + CPF6R-7.

```bash
bash scripts/mac-explorer-cpf5-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-cpf6-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
# veya tek repo kapısı: node scripts/verify-cpf6-intel-field-signoff.mjs
```

Repo only:

```bash
node scripts/verify-cpf6-intel-field-signoff.mjs
node scripts/verify-cpf6-intel-field-chain.mjs
```

R0 operatör: `shell_export_web_compat_parity_status_json` → `cpf6-web-compat-status-last.json` (`docs/CPF6_WEB_COMPAT_100.md`).

R1 Ayarlar: Ayarlar → Motor — `Saha kapsamı`, fixture katalog satırları (`node scripts/verify-cpf6-web-compat-r1-macos-ui.mjs`).

R2 golden smoke saha: `bash scripts/mac-explorer-cpf6-golden-field-smoke.sh "/Applications/Lertivaint Explorer.app"` → `cpf6-golden-smoke-last.json`.

R3 WPT alt küme saha: `bash scripts/mac-explorer-cpf6-wpt-field-smoke.sh "/Applications/Lertivaint Explorer.app"` → `cpf6-wpt-field-last.json`.

R4 golden 50 saha: `bash scripts/mac-explorer-cpf6-golden-fifty-field-smoke.sh "/Applications/Lertivaint Explorer.app"` → `cpf6-golden-fifty-field-last.json`.

R5 kırılma raporu saha: `bash scripts/mac-explorer-cpf6-breakage-field-smoke.sh "/Applications/Lertivaint Explorer.app"` → `cpf6-breakage-field-last.json`.

R6 program kapanış: `bash scripts/mac-explorer-cpf6-web-compat-program-r6-signoff.sh "/Applications/Lertivaint Explorer.app"` → `cpf6-web-compat-program-signoff-last.json`.

İlk macOS çalıştırmada `verify-cpf3-fluidity-100-r0` darwin’de `cargo test -p explorer-desktop osr_paint_tick_hz_intel_budget_met` derler; çıktı görünür, birkaç dakika sürebilir (donma değil). Smoke’u ayrı terminalde veya verify bittikten sonra çalıştırın.

### CPF-3 saha Hz (`cpf3-fluidity-saha-measure-v1`)

Araç çubuğu **Hz** veya **⌥⌘F**; **⌥⌘I** ship Inspector konsolu salt okunur (`invoke` yok). `cpf3-fluidity-status-last.json` yalnızca son **Akıcılık** export’udur — `python3` dosyayı canlı ölçmez.

```bash
bash scripts/mac-explorer-quick-strings.sh "/Applications/Lertivaint Explorer.app"
strings "/Applications/Lertivaint Explorer.app/Contents/MacOS/explorer-desktop" | grep presentOsrLiveFrameFromCachedShmFast
```

**Sıra:** example.com (Hub kapalı) → 30 sn scroll → panel **Akıcılık** → `fused_hz_estimate` ≥ 12 → `bash scripts/mac-explorer-cpf3-field-100-signoff.sh`.

### Parity sıra (hazırlık → holistic → kapanış)

Detay: `docs/PARITY_FAZ_OPERATOR_SEQUENCE.md` (`parity-faz-operator-sequence-v1`).

```bash
bash scripts/mac-explorer-parity-faz-operator.sh prepare
# … sıra 1…9 operatör hazırlığı (CPF-3 scroll/Akıcılık, CPF-5/8 hub export, CPF-6/7/9 IPC) …
bash scripts/mac-explorer-parity-holistic-test.sh
bash scripts/mac-explorer-parity-program-close.sh "/Applications/Lertivaint Explorer.app"
```

İlk iki sıra kısayolu: `bash scripts/mac-explorer-parity-faz1-faz2-operator.sh` (= `run --through 2`). CI/Linux’ta holistic: `PARITY_REQUIRE_MAC_STATUS=0 bash scripts/mac-explorer-parity-holistic-test.sh`.

## Vitrin canlı sürüm

```bash
node scripts/verify-live-vitrin-releases.mjs --quick
```

Vitrin sürümü ile `strings …/Lertivaint\\ Explorer | grep EXPLORER_SHELL_FIX_WAVE` aynı dalga olmalı.

## OSR parity matrisi

```bash
bash scripts/mac-explorer-osr-parity-matrix.sh "/Applications/Lertivaint Explorer.app"
```

Boyut tablosu ve Intel saha yüzdeleri: [COMPETITOR_UX_100_PHASED_PLAN.md](COMPETITOR_UX_100_PHASED_PLAN.md) (CPF-0 · motor: [CPF1_CEF_MOTOR_100.md](CPF1_CEF_MOTOR_100.md)).