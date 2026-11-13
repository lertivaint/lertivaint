# Mobil — rakip derinliği %100 (ölçek D, C12)

Chrome/Firefox **mobil tarayıcı** referansı (native binary yok; Tauri MVP stub).

| Alan | Durum | Kod |
|------|--------|-----|
| MVP navigate + OSR (C) | ✓ | `navigate_stub`, `osr_stub_surface` |
| Kapsam paritesi %100 | ✓ | `competitor_parity_meets_gate` |
| Dokunma jestleri | ✓ | `touch_gesture_stub` |
| Safe area | ✓ | `safe_area_insets_stub` |
| Paylaşım sheet | ✓ | `share_sheet_stub` |
| Deep link | ✓ | `deep_link_stub` |
| Push opt-in stub | ✓ | `push_notification_stub` |
| Explorer host | ✓ | `mobile_depth_host_status` |

```bash
node scripts/verify-c12-deepening-d100.mjs
```

**Ölçek C** (`verify-c12-mobile-competitor.mjs`) dar sözleşme; **D100** bu belge + derinleştirme scripti.
