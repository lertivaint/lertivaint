# Fuzz hedefleri

Faz 1.2 stub; CI’da çalışmaz. Yerel (nightly):

```bash
rustup toolchain install nightly
cargo install cargo-fuzz
cd crates/lertiva-net/fuzz
cargo fuzz run parse_url -- -max_total_time=10
```

Hedefler:

| Hedef | Crate | Fonksiyon |
|-------|-------|-----------|
| `parse_url` | `lertiva-net` | `parse_url` |
| `redirect_chain` | `lertiva-net` | `follow_redirects` |
