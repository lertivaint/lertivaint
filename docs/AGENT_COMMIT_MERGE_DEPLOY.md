# Agent ritmi — commit · merge · deploy

**Kullanıcı talimatı (sabit):** Cloud Agent kod yazar; **commit, GitHub merge ve (gerekiyorsa) vitrin deploy** kullanıcıya bırakılmaz.

## Sunucu kuralı

[deploy/lertivault-xyz/SERVER_ISOLATION.md](../deploy/lertivault-xyz/SERVER_ISOLATION.md) — **winlrt’ye asla dokunma.** Deploy hedefi yalnızca `/var/www/lertivault-explorer`.

## Chrome faz (P25, P26, …)

| Adım | Kim | Ne |
|------|-----|-----|
| 1 | Agent | `main`’den dal → S### ürün + tur + merge kapısı |
| 2 | Agent | Verify script’leri yeşil |
| 3 | Agent | Push + yığın PR + paket **merge → `main`** |
| 4 | Agent / Mac | `git pull` (Mac kullanıcı) |

**Sunucu:** Kabuk kodu (`apps/`, `crates/`) değişince **vitrin deploy şart değil**. `deploy/lertivault-xyz/` veya `releases/` değişince deploy.

## Vitrin deploy

```bash
# İsteğe bağlı özel key (Cloud Agent):
LERTIVAULT_SSH_IDENTITY=~/.ssh/lertivault_deploy_ed25519 \
LERTIVAULT_SSH=root@37.230.105.99 \
LERTIVAULT_PORT=23422 \
./scripts/deploy-lertivault-xyz.sh
```

`main`’e vitrin push sonrası: GitHub Actions [deploy-lertivault.yml](../.github/workflows/deploy-lertivault.yml) (secret: `LERTIVAULT_SSH_PRIVATE_KEY`), veya Cloud Agent `deploy-lertivault-xyz.sh` (deploy key; [VITRIN_PRODUCT_WAVE1.md](VITRIN_PRODUCT_WAVE1.md)).

## Mac (kullanıcı) — **zorunlu değil**

Kabuk fazları (P25, P26, …) için **varsayılan: hiçbir şey yapma.** Kaynak doğruluk = GitHub `main` + Agent merge + CI.

Mac yalnızca şu isteklerde gerekir:

- Masaüstü uygulamayı **yerelde çalıştırmak / denemek**
- **`.dmg` build** — varsayılan **agent / Mac worker**: [VITRIN_MACOS_PIPELINE.md](VITRIN_MACOS_PIPELINE.md) (`publish-vitrin-macos-unsigned.sh`)
- İsteğe bağlı: `git pull` + verify (Agent zaten merge öncesi çalıştırır)

```bash
# Sadece sen yerelde test/build istediğinde:
cd ~/dev/lertivaint && git pull origin main
```

## Tek seferlik: Cloud Agent deploy anahtarı

Sunucuda `root` için `authorized_keys` içine agent public key (etiket: `cursor-cloud-lertivault-deploy`). Detay: [deploy/lertivault-xyz/DEPLOY_KEYS.md](../deploy/lertivault-xyz/DEPLOY_KEYS.md).