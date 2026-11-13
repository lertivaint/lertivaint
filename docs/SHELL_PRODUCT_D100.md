# Kabuk ürün hattı ↔ D100 ayrımı (S10 kilit)

**Ürün hattı:** `main` üzerindeki **S0–S10** kabuk fazları (`docs/SHELL_PRODUCT_100.md`).  
**D100 hattı:** CEF / entegrasyon derinlik PR’ları (ör. `cursor/cef-d100-c3-7ba5`) — geçici stub ve köprü kodu **yalnızca** orada kalır; ürün hattına geri sızmaz.

## Ürün doğruluk kaynağı

| Katman | Dosya / komut |
|--------|----------------|
| Shell state | `crates/lertiva-shell/src/*.rs` |
| Desktop IPC | `apps/explorer-desktop/src-tauri/src/lib.rs` |
| B2 kapı | `node scripts/verify-b2-shell-e2e.mjs` |
| S10 kilit | `node scripts/verify-shell-product-s10.mjs` |
| Klavye turu | `node scripts/run-shell-keyboard-tour.mjs` |

Kalıcı durum: **`profiles/{id}/shell-state.json` sürüm 31** (`PERSIST_VERSION`; P4 S41 başarısız indirme Enter yeniden dene) + `profiles.json`; `LERTIVAINT_SHELL_STATE` yalnızca `default` profilini override eder.

## Yasak tanımlayıcılar (ürün hattında)

Aşağıdaki adlar `crates/lertiva-shell` içinde **bulunmamalı** (S1–S9 ürün API’leri kullanılır):

- `bookmark_bar_stub_status`
- `find_in_page_stub`
- `active_tab_group_stub`, `tab_group_stub`
- `download_shelf_stub`, `push_download_stub`
- `omnibox_suggest_stub`, `omnibox_history_stub`
- `tab_pin_stub`, `tab_drag_stub`
- `keyboard_tour_stub`
- `closed_tab_reopen_stub`
- `bookmark_folder_stub`
- `browsing_history_stub`
- `site_permission_stub`

**İzinli:** renderer/OSR meta bayrakları (ör. `osr_cef_accelerated_stub`) — CEF hızlandırma sinyali, kabuk chrome stub’ı değildir.

## D100 dalında kalması gerekenler

- CEF-only köprüler, deneysel `*_stub` yer imi / find / download köprüleri
- Ürün PR’larında ( `cursor/shell-product-s*` ) bu adlar için `verify-b2` ve `verify-shell-product-s10` **kırmızı** olmalıdır

## Yığılmış ürün PR sırası (referans)

S1…S10 ürün kodu: **#571 → #572 → #573 → #575 → #576 → #577 → #578 → #579 → #580 → #581** — alta doğru merge; `main` için [SHELL_PRODUCT_MERGE.md](SHELL_PRODUCT_MERGE.md).

## S10 kapanış

```bash
cargo test -p lertiva-shell s10_
node scripts/verify-shell-product-s10.mjs
```

İlişkili: [SHELL_PRODUCT_100.md](SHELL_PRODUCT_100.md) · [SHELL_UX_100.md](SHELL_UX_100.md)
