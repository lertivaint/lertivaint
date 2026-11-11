# Lertivaint

<p align="center">
  <img src="branding/logo.svg" alt="Lertivaint Explorer" width="120" height="120"/>
</p>

**Lertivaint Explorer** — kurumsal ölçekte modüler tarayıcı (Rust çekirdek + embed motor MVP). **Lertiva Zip**, **Lertica Arc**, **Lertiva Page** entegrasyonları planlı.

## Lisans

[MIT](LICENSE)

## Hızlı başlangıç

```bash
git clone https://github.com/lertivaint/lertivaint.git
cd lertivaint
npm install
rustup toolchain install stable   # bir kez
npm run check                     # fmt, clippy, test, build
```

Gereksinim: **Node.js 20+**, **Rust 1.83+** ([rust-toolchain.toml](rust-toolchain.toml)).

## Depo yapısı

| Dizin | Açıklama |
|-------|----------|
| `crates/lertiva-*` | Rust çekirdek (IPC, policy, net) |
| `packages/` | Legacy placeholder |
| `integrations/` | Lertiva adaptörleri |
| `branding/` | Logo ve ikon |
| `docs/` | [Strateji](docs/STRATEGY.md), [Faz planı](docs/ROADMAP.md), ADR, [güvenlik bildirimi](docs/BUG_BOUNTY.md), [sürüm kanalı](docs/RELEASE_CHANNEL.md) |
| `.cursor/rules/` | Cursor ajan kuralları |

## Cursor

[AGENTS.md](AGENTS.md) ve `.cursor/rules/00–08`.

## GitHub Actions

`check`, `rust`, `auto-merge-cursor`, `deploy`, `apply-github-setup`. Kurulum: [docs/GITHUB_SETUP.md](docs/GITHUB_SETUP.md).

## Yol haritası

**Faz 1 (aktif):** Rust crate’ler ve testler. **Faz 2:** Tauri kabuk + motor spike. Detay: [docs/ROADMAP.md](docs/ROADMAP.md).
