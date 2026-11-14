# Mac worker bağlama (Cursor self-hosted)

Amaç: Cloud Agent’ın **sizin Mac’inizde** `publish-vitrin-macos-unsigned.sh` çalıştırması → vitrinde Mac `.dmg` ([VITRIN_MACOS_PIPELINE.md](VITRIN_MACOS_PIPELINE.md)).

Resmi referans: [My Machines](https://cursor.com/docs/cloud-agent/self-hosted/my-machines).

## 1. Cursor tarafı (web, bir kez)

1. **Dashboard → Cloud Agents → Self-Hosted** — **Allow Personal Machines** (veya team’de **Allow Self-Hosted Machines**) açık olsun.
2. Gerekirse **API Keys** ile headless Mac için anahtar oluşturun.

## 2. Mac’te Cursor CLI

Terminal (macOS):

```bash
curl https://cursor.com/install -fsS | bash
agent --version
agent login
```

Tarayıcı yoksa:

```bash
export CURSOR_API_KEY="…"   # Dashboard → API Keys
```

## 3. Repo + build önkoşulları

```bash
git clone https://github.com/lertivaint/lertivaint.git
cd lertivaint
./scripts/mac-worker-once-setup.sh
```

- **Xcode Command Line Tools** (`xcode-select --install`)
- **Rust** (`rustup` — script yoksa kurar)
- İlk `cargo build -p explorer-desktop` uzun sürebilir (bir kez)

## 4. Vitrin deploy anahtarı (Mac’te, bir kez)

Private key **repoda değil** — [deploy/lertivault-xyz/DEPLOY_KEYS.md](../deploy/lertivault-xyz/DEPLOY_KEYS.md).

Mac’e yalnızca deploy çiftinin **private** kısmını koyun:

```bash
mkdir -p ~/.ssh && chmod 700 ~/.ssh
# Dosya: ~/.ssh/lertivault_deploy_ed25519 (chmod 600)
```

Ortam (`~/.zshrc` veya worker’ı başlattığınız shell):

```bash
export LERTIVAULT_SSH=root@37.230.105.99
export LERTIVAULT_PORT=23422
export LERTIVAULT_SSH_IDENTITY="$HOME/.ssh/lertivault_deploy_ed25519"
```

Worker sürekli açıksa bu `export` satırları o oturumda yüklü olmalı (ör. `launchd` `EnvironmentVariables` veya profil).

## 5. Worker’ı başlatın (açık kalsın)

Sabit isim önerisi — agent buradan hedefler: **`lertiva-mac`**

```bash
cd ~/path/to/lertivaint   # git remote = lertivaint/lertivaint olmalı
export LERTIVAULT_SSH=root@37.230.105.99
export LERTIVAULT_PORT=23422
export LERTIVAULT_SSH_IDENTITY="$HOME/.ssh/lertivault_deploy_ed25519"

agent worker start --name "lertiva-mac" --worker-dir "$PWD"
```

İsteğe bağlı GUI testleri için: `agent worker --computer-use --name "lertiva-mac" start`

Sorun giderme:

```bash
agent worker debug
agent worker start --name "lertiva-mac" --debug --verbose
```

Worker **yalnızca `agent worker start` çalışırken** listede görünür.

### Arka planda tutmak (isteğe bağlı)

`tmux` / `screen` veya macOS `launchd`. Örnek: worker komutunu Login Items altında ayrı bir Terminal sekmesinde bırakmak yeterli.

## 6. Agent’ı bu Mac’e yönlendirme

| Yol | Nasıl |
|-----|--------|
| Web | [cursor.com/agents](https://cursor.com/agents) → runtime → **My Machines** → `lertiva-mac` |
| Slack/GitHub yorum | `@Cursor worker=lertiva-mac main’den Mac vitrin publish yap` |
| Bu sohbet | Worker açıkken yazın: *“Mac worker hazır, vitrin publish”* |

Cloud Agent’ın yapacağı iş (Mac’te):

```bash
git pull origin main
./scripts/publish-vitrin-macos-unsigned.sh
node scripts/verify-live-vitrin-releases.mjs
```

Siz yalnızca [lertivault.xyz/#download](https://lertivault.xyz/#download) üzerinden indirirsiniz.

## Kontrol listesi

- [ ] Dashboard’da personal/self-hosted machines izni
- [ ] `agent login` (veya API key)
- [ ] `lertivaint` klon + `mac-worker-once-setup.sh`
- [ ] Deploy SSH private key + `LERTIVAULT_*` env
- [ ] `agent worker start --name lertiva-mac` **çalışıyor**
- [ ] Sohbette “worker hazır” → agent publish + canlı verify