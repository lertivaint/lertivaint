# Mac worker bağlama (Cursor self-hosted)

Amaç: Cloud Agent’ın **sizin Mac’inizde** `publish-vitrin-macos-unsigned.sh` çalıştırması → vitrinde Mac `.dmg` ([VITRIN_MACOS_PIPELINE.md](VITRIN_MACOS_PIPELINE.md)).

Resmi referans: [My Machines](https://cursor.com/docs/cloud-agent/self-hosted/my-machines).

## 1. Cursor tarafı (web, bir kez)

1. **Dashboard → Cloud Agents → Self-Hosted** — **Allow Personal Machines** (veya team’de **Allow Self-Hosted Machines**) açık olsun.
2. Gerekirse **API Keys** ile headless Mac için anahtar oluşturun.

## 2. Mac’te Cursor CLI

### macOS sürümü (önemli)

Güncel `agent` paketi gömülü Node ile **macOS 13.5+** hedefler. Terminal’de şunu çalıştırın:

```bash
sw_vers
```

`dyld: Symbol not found` + `built for Mac OS X 13.5` görürseniz sistem **Monterey 12 / Big Sur 11** vb. olabilir — CLI bu Mac’te **çalışmaz** (Cursor forum: Monterey Intel’de bilinen uyumsuzluk).

| Durum | Ne yapılır |
|--------|------------|
| Ventura 13.5+ veya Sonoma/Sequoia | Aşağıdaki `curl … install` + `agent login` |
| **Big Sur 11** veya Monterey 12 (ör. MacBook Air 2017) | **Worker + brew `gh` genelde yok** → [MAC_BIGSUR_VITRIN.md](MAC_BIGSUR_VITRIN.md) (SSH clone + publish) |
| Monterey 12, agent yine çöküyor | [Plan B](#plan-b-worker-olmadan-eski-macos-veya-agent-çöküyorsa) |
| Yükseltme mümkün | Sistem Ayarları → yazılım güncellemesi → en az **13.5** |

Kurulum (uyumlu macOS):

```bash
curl https://cursor.com/install -fsS | bash
agent --version
agent login
```

Tarayıcı yoksa:

```bash
export CURSOR_API_KEY="…"   # Dashboard → API Keys
```

Eski sürüme düşürme yalnızca `~/.local/share/cursor-agent/versions/` içinde **eski bir build kaldıysa** mümkün; yeni kurulumda genelde tek sürüm kalır.

## 3. Repo + build önkoşulları

Repo **private** — anonim `https://github.com/...` ile `Repository not found` normaldir.

**Önerilen (GitHub CLI):**

```bash
brew install gh    # yoksa https://cli.github.com
gh auth login      # hesap: lertivaint erişimi olan kullanıcı
gh repo clone lertivaint/lertivaint
cd lertivaint
```

**Alternatif SSH:**

```bash
ssh-keygen -t ed25519 -C "macbook" -f ~/.ssh/id_ed25519 -N ""
# GitHub → Settings → SSH keys → public key yapıştır
git clone git@github.com:lertivaint/lertivaint.git
cd lertivaint
```

Sonra:

```bash
git checkout main && git pull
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

## Plan B: worker olmadan (eski macOS veya agent çöküyorsa)

Worker = otomasyon. **Vitrin için asıl iş** Mac’te tek script:

1. `gh repo clone` veya SSH ile repoyu alın (yukarı).
2. Deploy anahtarı + `LERTIVAULT_*` (aşağı, §4).
3. Sadece build + vitrin (agent worker gerekmez):

```bash
cd lertivaint
./scripts/publish-vitrin-macos-unsigned.sh
```

Bu, Linux agent’ın yaptığı deploy’u da yapar (`LERTIVAULT_SSH` tanımlıysa).  
İsterseniz bitince buraya *“dmg vitrine gitti”* yazın; cloud agent `verify-live-vitrin-releases` ile kontrol eder.

Uzun vadede otomasyon için **macOS 13.5+** bir Mac’te `agent worker start --name lertiva-mac` gerekir (Intel 2017 Monterey’de genelde mümkün değil).

## Kontrol listesi

- [ ] `sw_vers` → 13.5+ ise worker yolu; değilse Plan B veya başka Mac
- [ ] Dashboard’da personal/self-hosted machines izni (worker için)
- [ ] `gh auth login` + clone (private repo)
- [ ] `agent login` (worker için, uyumlu macOS)
- [ ] Deploy SSH private key + `LERTIVAULT_*` env
- [ ] Worker: `agent worker start --name lertiva-mac` **çalışıyor** *veya* Plan B publish
- [ ] Sohbette “hazır” → agent verify (+ gerekiyorsa deploy)