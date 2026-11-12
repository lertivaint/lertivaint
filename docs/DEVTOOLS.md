# DevTools (E11)

Chromium/CEF **uzaktan hata ayıklama** varsayılan olarak **kapalıdır**. Açmak için açık opt-in gerekir.

## Yerel kullanım (önerilen)

```bash
export LERTIVAINT_DEVTOOLS=1
export LERTIVAINT_DEVTOOLS_UI_ACK=1
export LERTIVAINT_DEVTOOLS_PORT=9222   # isteğe bağlı, varsayılan 9222
# Bağlantı yalnızca loopback:
export LERTIVAINT_DEVTOOLS_BIND=127.0.0.1
```

Explorer’ı başlattıktan sonra Tauri `devtools_status` veya tarayıcıdan:

`http://127.0.0.1:9222` (CEF remote debugging / inspector)

Renderer child’a `REMOTE_DEBUGGING_PORT` aktarılır (`apply_production_renderer_env`).

## Güvenlik

| Kural | Açıklama |
|-------|----------|
| Varsayılan | **127.0.0.1** / `localhost` / `::1` |
| Uzak arayüz | Yalnızca `LERTIVAINT_DEVTOOLS_POLICY_REMOTE=1` (kurumsal policy) ile |
| Üretim gate | `LERTIVAINT_DEVTOOLS_STRICT=1` + UI onayı |

Loopback dışı `LERTIVAINT_DEVTOOLS_BIND` policy bayrağı olmadan **reddedilir**.

## Doğrulama

```bash
node scripts/verify-e11-devtools.mjs
```

Üretim gate: `lertiva_core::devtools::evaluate_devtools_production_gate()`.
