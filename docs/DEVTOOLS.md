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

## Explorer UI (B11)

Araç çubuğunda **DevTools** paneli: güvenlik uyarısını onaylamadan açılamaz (varsayılan **kapalı**). Tauri:

- `set_devtools_user_enabled(enable, security_ack, port?)`
- `devtools_health_check`

Detay: [DEVTOOLS_PRODUCT_B11.md](DEVTOOLS_PRODUCT_B11.md).

## Sayfa Elements (ED-1)

Port açıkken Explorer kabuğu **Sayfa Elements inspector** (`shell_open_page_devtools`) ile aktif CEF sekmesine Chromium DevTools Frontend bağlar (harici Chrome gerekmez). Kabuk WK konsolu (`shell_open_web_inspector`) sayfa DOM'unu göstermez.

Plan: [CPF8_ELEMENTS_DOM_100_PLAN.md](CPF8_ELEMENTS_DOM_100_PLAN.md).

## Doğrulama

```bash
node scripts/verify-e11-devtools.mjs
node scripts/verify-b11-devtools-smoke.mjs
```

Üretim gate: `lertiva_core::devtools::evaluate_devtools_production_gate()`.
