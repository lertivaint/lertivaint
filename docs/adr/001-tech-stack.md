# ADR-001: Teknoloji yığını — Rust çekirdek + embed motor MVP

**Durum:** Kabul edildi  
**Tarih:** 2026-11-11

## Bağlam

Global ölçekte tarayıcı; kısa vadede kullanıcıya sunulabilir MVP; uzun vadede Lertiva entegrasyonları.

## Karar

1. **Rust workspace** (`crates/`) — IPC, politika, ağ sözleşmeleri, süreç modeli.
2. **MVP rendering** — sıfırdan motor yerine **Chromium/CEF** (veya eşdeğer embed) Faz 2 spike; kendi chrome UI Rust/Tauri.
3. **Node** yalnızca repo orchestration (`scripts/`, CI glue).
4. **JavaScript paketleri** (`packages/*`) yavaş yavaş `crates/` veya `apps/` ile değiştirilir; eski yol `archive/` ile taşınır.

## Reddedilen alternatifler

| Alternatif | Neden red |
|------------|-----------|
| Electron-only ürün | Bellek, güvenlik algısı, kurumsal sandbox zayıf |
| Sıfırdan HTML motor (Faz 1) | Yıllar süren uyumluluk maliyeti |
| C++ only çekirdek | IPC/memory bug yüzeyi; Rust tercih |

## Sonuçlar

- CI’da `rust.yml` zorunlu.
- Her crate: test + `clippy -D warnings`.
- CEF eklendiğinde `THIRD_PARTY_NOTICES` güncellenir.
