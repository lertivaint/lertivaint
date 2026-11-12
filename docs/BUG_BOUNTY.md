# Bug bounty (Faz 5)

Lertivaint Explorer güvenlik açığı bildirimleri önceliklidir. Ücretli bounty programı Faz 5 devamında platform sağlayıcısı ile açılacaktır; şimdilik **sorumlu bildirim + public kredi** (CHANGELOG / advisory).

## Kapsam (in-scope)

| Alan | Örnek |
|------|--------|
| `crates/lertiva-core` | IPC deserialization, path traversal |
| `crates/lertiva-policy` | Mixed content bypass |
| `apps/explorer-desktop` | Tauri command injection, UI XSS (lertiva://) |
| `integration-production-server` | Auth bypass, parametre injection |
| `integrations/*` | Zip slip, Arc graph injection |
| CI / supply chain | `deny.toml`, Actions secrets sızıntısı |

## Kapsam dışı (out-of-scope)

- Henüz merge edilmemiş deneysel dallar
- Üçüncü parti CEF/Chromium çekirdek bug’ları (upstream’e yönlendirin)
- Sosyal mühendislik, DoS hacmi testi
- Otomatik tarayıcı bulguları doğrulanmadan (PoC şart)

## Bildirim

1. GitHub **Private vulnerability reporting**: repo → Security → Report a vulnerability  
2. Alternatif: `SECURITY.md` iletişim kanalı  
3. Kamuya açık issue veya PR **açmayın** (koordineli açıklama öncesi).

## Süreç

1. 72 saat içinde ilk yanıt (hedef)  
2. Triyaj: severity (CVSS tahmini)  
3. Patch + `SECURITY` advisory (GitHub veya GHSA)  
4. Sürüm: `v*.*.*` tag → [RELEASE_CHANNEL.md](RELEASE_CHANNEL.md)

## Triage SLA (E8)

| Severity (tahmini) | İlk yanıt | Triyaj kararı | Patch hedefi | Advisory |
|--------------------|-----------|---------------|--------------|----------|
| Kritik (RCE, sandbox escape) | **24 saat** | 48 saat | 7 gün | Koordineli açıklama öncesi private |
| Yüksek (auth bypass, UXSS lertiva://) | **72 saat** | 5 iş günü | Sonraki patch train | GHSA ile |
| Orta / düşük | 5 iş günü | 10 iş günü | Planlı minor | CHANGELOG |

Operatör release gate: `LERTIVAINT_BOUNTY_SLA_ACK=1` — bkz. [SDL_PRODUCTION.md](SDL_PRODUCTION.md).

## Güncelleme kanalı

Kullanıcılar imzalı/kanallı güncellemeleri [RELEASE_CHANNEL.md](RELEASE_CHANNEL.md) üzerinden takip eder; güvenlik yamaları **patch** semver (`v0.0.x`).
