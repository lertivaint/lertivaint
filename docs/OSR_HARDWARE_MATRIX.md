# OSR donanım matrisi (B5)

**B5 kapanışı:** dma-buf/VK + Tauri texture yolu referans donanımda doğrulanır; CI’da `e2e_wired` (GPU runner zorunlu, yoksa documented skip).

## Referans profiller (ilk liste)

| Profil | OS | GPU yolu | Not |
|--------|-----|----------|-----|
| R1 | Linux x86_64 | Vulkan dmabuf | üretim hedefi |
| R2 | Linux x86_64 | SHM/fd fallback | GPU yok smoke |
| R3 | (plan) | Win/macOS | B5.1 genişletme |

## Perf budget (B5)

- Frame submit → present: üst sınır `scripts/check-perf-budget.mjs` (genişletilecek)

**Durum:** iskelet — B5 PR’larında satırlar **verified** olarak işaretlenecek.
