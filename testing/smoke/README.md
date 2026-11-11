# Duman testleri

## Faz 2 — `example.com`

Otomatik (CI):

```bash
cargo test -p lertiva-shell smoke_open_example_com
```

Manuel (GUI):

1. `cargo run -p explorer-desktop` (`apps/explorer-desktop/src-tauri`)
2. Omnibox: `example.com` → **Git**
3. iframe içinde Example Domain görünür
