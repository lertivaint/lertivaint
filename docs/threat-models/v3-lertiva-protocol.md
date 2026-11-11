# Threat model v3 — `lertiva://` handlers

| Risk | Mitigasyon (stub) |
|------|-------------------|
| Kötü niyetli URL | Parse + product allowlist |
| Yetkisiz ürün | `CapabilityRegistry` |
| FS / ağ sızıntısı | Stub — IO yok |
| UI spoofing | Tauri henüz JSON önizleme göstermiyor |

Üretim: handler başına izin, kullanıcı onayı, audit log.
