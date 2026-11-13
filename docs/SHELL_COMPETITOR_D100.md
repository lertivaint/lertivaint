# Kabuk — rakip derinliği %100 (ölçek D, C2)

Chrome/Firefox **günlük sürücü** derinliği (stub): yer imi çubuğu, sekme zoom, sayfada bul, sekme grupları, indirme rafı, oturum restore.

| Alan | Durum | Kod |
|------|--------|-----|
| Omnibox / geçmiş (C) | ✓ | `navigate_active`, `go_back_active` |
| Yer imi çubuğu stub | ✓ | `bookmark_bar_stub_status` |
| Sekme zoom | ✓ | `set_active_zoom`, `active_zoom_factor` |
| Sayfada bul stub | ✓ | `find_in_page_stub` |
| Sekme grubu stub | ✓ | `active_tab_group_stub` |
| İndirme rafı stub | ✓ | `push_download_stub`, `download_shelf_stub` |
| Oturum snapshot | ✓ | `session_restore_snapshot` |
| Explorer host | ✓ | `shell_depth_host_status` |

```bash
node scripts/verify-c2-deepening-d100.mjs
```

**Ölçek C** (`verify-c2-shell-competitor.mjs`) dar sözleşme; **D100** bu belge + derinleştirme scripti.
