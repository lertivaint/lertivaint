# Sunucu izolasyonu — winlrt vs lertivault

**Her deploy / SSH işleminden önce bu dosyayı oku.**

Bu repository’nin sunucu kapsamı **yalnızca** Lertivaint Explorer vitrinidir (`lertivault.xyz`). Aynı makinede (`srv.winlrt.com.tr`, `37.230.105.99:23422`) çalışan **winlrt / diğer üretim programı ile hiçbir bağlantı yoktur** ve **o programa kesinlikle dokunulmaz**.

| | winlrt (yasak) | lertivault (izinli) |
|--|----------------|---------------------|
| Amaç | Ayrı canlı program | Explorer indirme vitrini |
| Dosya / nginx | Dokunma | `deploy/lertivault-xyz/`, `/var/www/lertivault-explorer` |
| Domain | winlrt alan adları | `lertivault.xyz` |

Deploy:

```bash
LERTIVAULT_SSH=root@37.230.105.99 LERTIVAULT_PORT=23422 ./scripts/deploy-lertivault-xyz.sh
```

Parolayı repoya veya bu dosyaya **yazmayın**; SSH key veya ortam değişkeni kullanın.

Agent / CI ritmi: [docs/AGENT_COMMIT_MERGE_DEPLOY.md](../../docs/AGENT_COMMIT_MERGE_DEPLOY.md) · anahtarlar: [DEPLOY_KEYS.md](DEPLOY_KEYS.md)