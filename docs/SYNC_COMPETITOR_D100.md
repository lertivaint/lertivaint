# Sync / PWA — rakip derinliği %100 (ölçek D, C13)

Chrome/Firefox **Sync** referansı (secret / gerçek sunucu yok): yer imi ağacı, birleştirme, çift yönlü simülasyon, bulut zarfı stub, sekme oturumu.

| Alan | Durum | Kod |
|------|--------|-----|
| Reading list (B13) | ✓ | `simulate_two_profile_sync`, export/import UI |
| Bookmark tree | ✓ | `export_bookmark_tree`, `import_bookmark_tree` |
| Bidirectional merge | ✓ | `simulate_bidirectional_reading_list_sync` |
| Conflict (LWW) | ✓ | `merge_reading_entries` |
| Cloud envelope stub | ✓ | `cloud_sync_envelope_roundtrip` |
| Tabs session fixture | ✓ | `tabs_session_fixture` |
| Explorer host | ✓ | `sync_depth_host_status` |

```bash
node scripts/verify-c13-deepening-d100.mjs
```

**Ölçek C** (`verify-c13-sync-competitor.mjs`) dar sözleşme; **D100** bu belge + derinleştirme scripti.
