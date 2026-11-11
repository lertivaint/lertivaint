# Lertivaint — Agent Playbook

Kalıcı kurallar: `.cursor/rules/` (00–08). Strateji: `docs/STRATEGY.md`, fazlar: `docs/ROADMAP.md`, ADR: `docs/adr/`.

## Ürün vizyonu

**Lertivaint Explorer** — global, kurumsal ölçekte modüler tarayıcı. **Rust çekirdek** (`crates/lertiva-*`), MVP motor embed (Faz 2), **Lertiva Zip / Arc / Page** entegrasyonları (Faz 4).

## Depo düzeni (zorunlu)

| Yol | Amaç |
|-----|------|
| `crates/` | **Birincil** — Rust: core, policy, net, … |
| `apps/` | Masaüstü kabuk (Faz 2+) |
| `packages/` | Legacy/placeholder; yeni kod buraya değil |
| `integrations/` | Lertiva adaptörleri |
| `branding/` | Logo ve ikon |
| `archive/` | Eski dosyalar — silme, taşı |
| `docs/{adr,threat-models,rfc}/` | Kararlar ve güvenlik |
| `scripts/` | `npm run check` = fmt/clippy/test/build |

## GitHub

1. Dal: `cursor/<isim>-7ba5` → push → PR → CI (`check` + `rust`) → auto-merge-cursor.
2. Threat/IPC değişikliği → `docs/threat-models/` veya PR notu.

## İlkeler (özet)

Karpathy + test-önce + sandbox/CORS + performans bütçesi + Rust clippy temiz. Ayrıntı: kurallar 01–08.

## Arşiv

`archive/YYYY-MM-DD/<eski-yol>/`
