# Mac indirme — bizim vitrin hattı (GitHub şart değil)

**Kullanıcı:** yalnızca [lertivault.xyz/#download](https://lertivault.xyz/#download) üzerinden indirir.  
**Kaynak:** `deploy/lertivault-xyz/releases/` + `manifest.json` (GitHub Release / Actions zorunlu değil).

## Mimari

```text
[Mac build]  package-macos-unsigned-dmg.sh
     ↓
[Repo]       stage-vitrin-macos-release.mjs  → manifest + SHA256SUMS
     ↓
[Vitrin]     deploy-lertivault-xyz.sh        → 37.230.105.99:/var/www/lertivault-explorer
     ↓
[Kullanıcı]  https://lertivault.xyz/releases/...
```

| Parça | Nerede | Kim |
|-------|--------|-----|
| Derleme + .dmg | **macOS** (Apple Silicon veya Intel) | Agent / Mac worker / tek seferlik Mac |
| Manifest | Git `deploy/lertivault-xyz/releases/manifest.json` | Agent commit veya doğrudan rsync |
| Canlı site | `lertivault.xyz` | `deploy-lertivault-xyz.sh` (SSH deploy key) |
| Güncelleme bildirimi | `releases/updater-dev.json` (isteğe bağlı) | `render-vitrin-updater-dev.mjs` |

## GitHub'da *yapmak zorunda olmadıklarımız*

| GitHub özelliği | Bizim yol |
|-----------------|-----------|
| Actions ile Mac build | **Mac'te** `publish-vitrin-macos-unsigned.sh` veya Cursor **self-hosted worker (Mac)** |
| GitHub Release / asset | Vitrin `releases/` dizini |
| `updater.json` (tag release) | Dev: `updater-dev.json` vitrinde; prod sonra [UPDATER.md](UPDATER.md) |

Actions yeşil olsa bile vitrin için **tek doğruluk kaynağı** sunucudaki `manifest.json` + dosyalar.

## Tek seferlik kurulum (Mac build)

1. Repo: `git clone` + `rustup` + `cargo build -p explorer-desktop` bir kez deneyin.
2. Vitrin deploy anahtarı: [deploy/lertivault-xyz/DEPLOY_KEYS.md](../deploy/lertivault-xyz/DEPLOY_KEYS.md) — Mac'te `~/.ssh/lertivault_deploy_ed25519`.
3. Ortam (Mac shell veya worker):

```bash
export LERTIVAULT_SSH=root@37.230.105.99
export LERTIVAULT_PORT=23422
export LERTIVAULT_SSH_IDENTITY=~/.ssh/lertivault_deploy_ed25519
```

## Her yeni Mac build (agent / Mac worker)

```bash
git pull origin main
./scripts/publish-vitrin-macos-unsigned.sh
```

Tek komut: derle → paketle → manifest → rsync.

## Mac worker bağlama

Adım adım: [MAC_WORKER_SETUP.md](MAC_WORKER_SETUP.md) (`agent worker start --name lertiva-mac`).

## Cloud Agent (sizin yerinize)

1. `main` merge sonrası agent **Mac worker** üzerinde `publish-vitrin-macos-unsigned.sh` çalıştırır.
2. Linux agent alternatifi: Mac'ten `.dmg` `scp` ile workspace'e, sonra  
   `./scripts/publish-vitrin-macos-from-dmg.sh dist/foo.dmg`
3. Doğrulama: `node scripts/verify-live-vitrin-releases.mjs` (Linux satırı + varsa Mac `.dmg`).

Mac worker yoksa: repoda job beklenir; **indirme linki vitrinde** olduğu sürece GitHub'a bağımlı değilsiniz.

## Linux agent (dmg hazır)

```bash
./scripts/publish-vitrin-macos-from-dmg.sh /path/to/Lertivaint_Explorer_*_unsigned_*.dmg
```

## Kapılar

```bash
node scripts/verify-vitrin-macos-pipeline.mjs
```

## Kullanıcı (siz)

1. Ön sayfayı açın → tabloda **macOS (… unsigned .dmg)**.
2. İndir → ilk açılış **Sağ tık → Aç**.
3. Yeni sürüm: manifest `version` / dosya adı değiştiyse **aynı sayfadan tekrar indirin** ([VITRIN_DEV_UPDATES.md](VITRIN_DEV_UPDATES.md)).

## İleride (imza)

Apple secret + notarize sonrası aynı hattı koruruz; yalnızca `macDmgStatus` ve Gatekeeper davranışı değişir ([SIGNED_RELEASE.md](SIGNED_RELEASE.md)).