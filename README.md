# Lertivaint

**Lertivaint Explorer** — modüler, Firefox benzeri tarayıcı altyapısı. Gelecekte **Lertiva Zip**, **Lertica Arc** ve **Lertiva Page** ile entegre çalışacak şekilde evrilecek.

## Lisans

[MIT](LICENSE) — açık kaynak yayın için hazır.

## Hızlı başlangıç

```bash
git clone https://github.com/lertivaint/lertivaint.git
cd lertivaint
npm install
npm run check
```

Gereksinim: **Node.js 20+** (şimdilik altyapı/CI; native tarayıcı kodu Faz 1+).

## Depo yapısı

| Dizin | Açıklama |
|-------|----------|
| `packages/` | Çekirdek modüller (`core`, `network`, `renderer`, `shell`) |
| `integrations/` | Lertiva ürün adaptörleri |
| `archive/` | Kullanımdan kalkan dosyalar |
| `docs/` | [Yol haritası](docs/ROADMAP.md), [mimari](docs/ARCHITECTURE.md) |
| `.cursor/rules/` | Cursor ajanı kalıcı kuralları |
| `AGENTS.md` | Ajan playbook özeti |

## Cursor ajanları

`AGENTS.md` ve `.cursor/rules/` her görevde geçerlidir: modüler yapı, arşivleme, test-önce, tarayıcı güvenliği, otomatik PR/merge/deploy beklentisi.

## GitHub otomasyonu

| Workflow | Tetikleyici | Amaç |
|----------|------------|------|
| **check** | PR + `main` push | lint, test, build, layout doğrulama |
| **auto-merge-cursor** | `cursor/*` PR + CI yeşil | Squash merge (Cursor agent PR) |
| **deploy** | `main` push | Production doğrulama, tarball artifact, isteğe bağlı webhook |

### İsteğe bağlı secret

| Secret | Açıklama |
|--------|----------|
| `DEPLOY_WEBHOOK_URL` | `main` merge sonrası hosting sağlayıcınıza POST (Vercel/Fly/custom) |

İlk kurulumda repo admin ayarları: [docs/GITHUB_SETUP.md](docs/GITHUB_SETUP.md) (auto-merge, dal silme, `production` ortamı, isteğe bağlı branch protection).

## Güvenlik

[Güvenlik politikası](SECURITY.md)

## Yol haritası

Fazlar ve rakip analizi: [docs/ROADMAP.md](docs/ROADMAP.md)
