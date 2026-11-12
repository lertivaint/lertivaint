# Major release — threat model review (E8)

Her **major** semver (`vX.0.0`) veya IPC/sandbox/OSR sınırı değiştiren **minor** tag öncesi doldurulur.

## Checklist

- [ ] En güncel threat model dosyaları okundu: `v0-browser-process`, `v1-mvp-desktop`, `v2-site-per-process`, `v2_5-renderer-subprocess`, `v3-lertiva-protocol`
- [ ] Bu release’te değişen sınırlar listelendi (PR linkleri)
- [ ] STRIDE: her yeni köprü için spoofing/tampering/repudiation/info disclosure/DoS/elevation satırı
- [ ] Sandbox / site-per-process etkisi değerlendirildi
- [ ] `lertiva://` ve entegrasyon handler’ları policy ile uyumlu
- [ ] Üçüncü parti (CEF) sürüm bump notu ve upstream advisory taraması
- [ ] CodeQL + `cargo audit` + `cargo deny` CI yeşil (merge commit)
- [ ] Güvenlik yamaları `BUG_BOUNTY.md` SLA’sına uygun kapandı

## Kayıt

Review tarihi: `________________`

Onaylayan: `________________`

`LERTIVAINT_THREAT_REVIEW_STAMP` = review tarihi (`YYYY-MM-DD`).
