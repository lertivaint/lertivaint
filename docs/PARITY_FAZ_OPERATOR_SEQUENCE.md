# Parity faz operatör sırası

**Kontrat:** `parity-faz-operator-sequence-v1`

Saha parity’si **sırayla** ilerler: önce tüm fazlar için operatör hazırlığı, sonra **bütünleşik test**, en sonda **program kapanışları** (field signoff kayıtları).

## Komutlar (Mac)

```bash
# 1) Faz hazırlık kontrol listesi + mevcut export dosyaları
bash scripts/mac-explorer-parity-faz-operator.sh prepare

# 2) Tüm fazlar bittikten sonra — repo + (Darwin) status denetimi
bash scripts/mac-explorer-parity-holistic-test.sh

# 3) Holistik test yeşil → program kapanışları (signoff JSON)
bash scripts/mac-explorer-parity-program-close.sh "/Applications/Lertivaint Explorer.app"
```

Ship: `git pull origin main` → `bash scripts/mac-vitrin-publish-cef-auto.sh`.

## Sıra (operatör hazırlığı)

| Sıra | CPF | Hazırlık | Status dosyası |
|------|-----|----------|----------------|
| 1 | CPF-3 Akıcılık (`cpf3-fluidity-saha-measure-v1`) | `example.com` — Hub **kapalı** — 30 sn scroll → **⌥⌘F** → **Akıcılık** | `cpf3-fluidity-status-last.json` |
| 2 | CPF-5 Sandbox (`cpf5-sandbox-saha-export-v1`) | Hub → **Sandbox saha dışa aktar** | `cpf5-sandbox-status-last.json` |
| 3 | CPF-6 Web uyumluluk | Headless batch (önerilen) veya IPC `shell_export_web_compat_parity_status_json` | `cpf6-web-compat-status-last.json` |
| 4 | CPF-7 Uzantılar | Aynı batch veya `shell_export_extensions_parity_status_json` | `cpf7-extensions-status-last.json` |
| 5 | CPF-8 DevTools | Hub → **DevTools saha dışa aktar** | `cpf8-devtools-status-last.json` |
| 6 | CPF-9 Sync/PWA | Aynı batch veya `shell_export_sync_pwa_parity_status_json` | `cpf9-sync-status-last.json` |

**Sıra 3–6 toplu (terminal, Explorer kapalı):**

```bash
osascript -e 'quit app "Lertivaint Explorer"' 2>/dev/null || true
bash scripts/mac-explorer-export-operator-parity-json.sh
```

Hub açıkken: **Yenile** tıklanınca `shell_export_operator_parity_json_files` tüm CPF-3…9 status dosyalarını yazar (0.0.43+ ship sonrası).
| 7–9 | CPF-10…12 | Ayarlar → Motor (tüketici yüzey); program zinciri holistik testte doğrulanır | (Intel smokes / program signoff) |

Detay: `docs/CPF3_FLUIDITY_100.md`, `docs/CPF5_SANDBOX_100.md`, `docs/CPF6_WEB_COMPAT_100.md`, …

## Holistik test

- Repo: `verify-parity-faz-operator-sequence.mjs`, `verify-cpf-consumer-surface-program.mjs`, `mac-explorer-intel-field-saha-suite.sh --fast`
- macOS: `~/Library/Application Support/lertivaint/*-status-last.json` varlığı (CPF-3…9)

## Kapanış

`mac-explorer-parity-program-close.sh` sırayla:

1. CPF-3…9 `mac-explorer-cpf*-field-100-signoff.sh`
2. CPF-4…12 Intel field smokes
3. CPF Intel + Shell Intel program signoff smokes

Kayıtlar: `*-field-100-signoff-last.json`, `intel-field-saha-suite-last.json`.