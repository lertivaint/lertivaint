# Deploy SSH anahtarları

## İzinli deploy

- Hedef: **`/var/www/lertivault-explorer`** only
- **winlrt** anahtarları / nginx / dizinleri — **dokunma**

## Mac (manuel deploy)

Kullanıcının `~/.ssh/id_ed25519.pub` sunucuda zaten kurulu olabilir.

## Cloud Agent (otomatik deploy)

Public key (sunucuya **bir kez** ekle):

```text
ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAILqdOCyt+lsZcNH1cynaSSuSPvmQTVuBeR7c73u2vu71 cursor-cloud-lertivault-deploy
```

Sunucuda (root, port 23422):

```bash
mkdir -p ~/.ssh && chmod 700 ~/.ssh
echo 'ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAILqdOCyt+lsZcNH1cynaSSuSPvmQTVuBeR7c73u2vu71 cursor-cloud-lertivault-deploy' >> ~/.ssh/authorized_keys
chmod 600 ~/.ssh/authorized_keys
```

**Private key repoya veya sohbete yazılmaz.** GitHub Actions için: Settings → Secrets → `LERTIVAULT_SSH_PRIVATE_KEY` (aynı çiftin private kısmı, yalnızca agent sunucusunda kalır).

## GitHub Actions secret’ları

| Secret | Değer |
|--------|--------|
| `LERTIVAULT_SSH_PRIVATE_KEY` | `cursor-cloud-lertivault-deploy` private key (multiline) |
| `LERTIVAULT_SSH_HOST` | `root@37.230.105.99` (opsiyonel; workflow varsayılanı var) |
| `LERTIVAULT_SSH_PORT` | `23422` (opsiyonel) |