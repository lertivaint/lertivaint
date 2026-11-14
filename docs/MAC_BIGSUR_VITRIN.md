# macOS 11 (Big Sur) — vitrin .dmg (agent / brew gh yok)

Bu profil: **Cursor `agent` çalışmaz** (macOS 13.5+ ister), **Homebrew `gh` kurulumu** genelde macOS 12+ ister.  
**Mac indirme paketi vitrinde yine mümkündür** — diğer siteler gibi: Mac’te derle → `publish-vitrin-macos-unsigned.sh`.

## 1. Repo (private) — `gh` olmadan

### A) SSH (önerilir)

```bash
ssh-keygen -t ed25519 -C "macbook-bigsur" -f ~/.ssh/id_ed25519 -N ""
cat ~/.ssh/id_ed25519.pub
```

GitHub → **Settings → SSH and GPG keys → New SSH key** → yapıştır.

```bash
ssh -T git@github.com
git clone git@github.com:lertivaint/lertivaint.git
cd lertivaint
git checkout main && git pull
```

### B) HTTPS + Personal Access Token

GitHub → **Settings → Developer settings → Personal access tokens** → classic → `repo` scope.

```bash
git clone https://github.com/lertivaint/lertivaint.git
# Username: GitHub kullanıcı adı
# Password: token (şifre değil)
cd lertivaint
```

`Repository not found` = giriş yok veya hesabın repoya erişimi yok.

### C) `gh` (brew olmadan)

[cli/releases](https://github.com/cli/cli/releases) — `macOS amd64` zip, Big Sur’da genelde çalışır:

```bash
unzip gh_*_macOS_amd64.zip
sudo mv bin/gh /usr/local/bin/
gh auth login
gh repo clone lertivaint/lertivaint
```

## 2. Araçlar (Big Sur)

```bash
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source "$HOME/.cargo/env"
```

Manifest için **Node** (staging script):

```bash
# https://nodejs.org — v18 veya v20 LTS installer (macOS 11)
node -v
```

## 3. Vitrin deploy (bir kez)

[deploy/lertivault-xyz/DEPLOY_KEYS.md](../deploy/lertivault-xyz/DEPLOY_KEYS.md) — private key `~/.ssh/lertivault_deploy_ed25519`, chmod 600.

```bash
export LERTIVAULT_SSH=root@37.230.105.99
export LERTIVAULT_PORT=23422
export LERTIVAULT_SSH_IDENTITY="$HOME/.ssh/lertivault_deploy_ed25519"
```

## 4. Paket + vitrin (asıl iş)

**Önce güncel `main`:** Premium Faz 1–6 kabuğu yalnızca güncel ağaçta (şu an `0.0.8`). Eski ağaçta `0.0.3` dmg üretilir; vitrin `vitrinProductVersion` ile uyumsuz kalır.

Mac publish `deploy/lertivault-xyz/releases/*` dosyalarını değiştirir; `git pull` bu yüzden sık **abort** olur. Önce:

```bash
cd ~/lertivaint
./scripts/mac-sync-main-for-vitrin.sh
```

Elle pull (yorum satırı **ayrı satırda** olmalı; `# ...` aynı satırda komutu bozar):

```bash
cd ~/lertivaint
git remote -v
git fetch origin
git checkout main
git stash push -u -m mac-vitrin -- Cargo.lock deploy/lertivault-xyz/releases/
git pull origin main
grep '^version' apps/explorer-desktop/src-tauri/Cargo.toml
```
export LERTIVAULT_SSH=root@37.230.105.99
export LERTIVAULT_PORT=23422
export LERTIVAULT_SSH_IDENTITY="$HOME/.ssh/id_ed25519"   # veya lertivault_deploy_ed25519
./scripts/publish-vitrin-macos-unsigned.sh
```

Çıktıda `Lertivaint_Explorer_0.0.8_unsigned_x86_64.dmg` (veya aynı sürüm) görülmeli; `0.0.3` ise `git pull` eksik demektir.

**Gerçek web (R3):** [MAC_R3_CEF_INTEL.md](MAC_R3_CEF_INTEL.md) — `./scripts/mac-r3-cef-pipeline.sh`

Publish öncesi teşhis:

```bash
./scripts/diagnose-mac-vitrin-tree.sh
```

`Cargo.toml` ile `vitrinProductVersion` eşleşmezse güncel script publish’i **durdurur** (eski 0.0.3 dmg vitrine gitmesin diye).

Hâlâ `v0.0.3` derleniyorsa tipik nedenler:

1. `git pull` yapılmadı veya farklı branch (çıktınızda `[publish-vitrin-macos] Cargo.toml sürüm:` satırı yoksa **eski** publish script’i kullanıyorsunuz).
2. `origin` başka bir fork — `git remote -v` içinde `lertivaint/lertivaint` olmalı; fork ise:  
   `git remote add upstream git@github.com:lertivaint/lertivaint.git`  
   `git fetch upstream && git checkout main && git merge upstream/main`
3. Yerel değişiklikler pull’u engelliyor — `git status`, gerekirse commit/stash sonra pull.

İlk seferde sadece build:

```bash
./scripts/mac-worker-once-setup.sh   # Rust + ilk cargo build (Node gerekir verify için)
```

`agent` / `agent worker` **gerekmez**.

## 5. Sonuç

- [lertivault.xyz/#download](https://lertivault.xyz/#download) → macOS satırı
- Bu Mac **x86_64** → Intel Mac `.dmg`; Apple Silicon için ayrı Mac gerekir

Canlı doğrulama (tam indirme ~30+ MiB, birkaç dakika sürebilir; stderr’de adımlar görünür):

```bash
node scripts/verify-live-vitrin-releases.mjs
node scripts/verify-live-vitrin-releases.mjs --quick   # sadece manifest + SHA256SUMS
```