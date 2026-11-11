# ADR-044: Secret-gated split push

## Durum

Kabul.

## Karar

`split-push-remote.yml` yalnızca:

- `confirm` input == `target`
- `SPLIT_PUSH_TOKEN`, `SPLIT_CORE_REMOTE` / `SPLIT_INTEGRATIONS_REMOTE` tanımlı

## Secrets

| Secret | Açıklama |
|--------|----------|
| `SPLIT_PUSH_TOKEN` | GitHub PAT (repo scope) |
| `SPLIT_CORE_REMOTE` | `git@github.com:org/lertivaint-core.git` |
| `SPLIT_INTEGRATIONS_REMOTE` | private integrations remote |

## Referans

[dist/split-push-remote.md](../dist/split-push-remote.md) (generated runbook)
