# ADR-002: IPC serileştirme — JSON (serde) MVP

**Durum:** Kabul edildi  
**Tarih:** 2026-11-11

## Karar

Faz 1.2–1.3 için `IpcEnvelope` **serde_json** ile encode/decode. Cap'n Proto veya protobuf Faz 2+ (sabit şema, sıfır kopya) değerlendirilir.

## Sonuçlar

- `lertiva-core::ipc_codec::{encode, decode}`
- ProcessRole dış dünyada snake_case string
