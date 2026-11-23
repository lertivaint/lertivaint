# Cursor agent relay (option A)

Shipped **Lertivaint Explorer** must not embed `CURSOR_API_KEY`. Operators run a private relay (Lertivault, Cloudflare Worker, etc.) that holds the key and calls `POST https://api.cursor.com/v1/agents`.

## Explorer → relay

**Env (Mac GUI):** `LERTIVAINT_CURSOR_AGENT_RELAY_URL` (HTTPS POST endpoint). Optional: `LERTIVAINT_CURSOR_RELAY_TOKEN` sent as `Authorization: Bearer …`.

**Request JSON** (`shell-cursor-agent-relay-v1`):

| Field | Description |
|-------|-------------|
| `contract` | Always `shell-cursor-agent-relay-v1` |
| `bundle_json` | Developer hub export (string) |
| `bundle_path` | Mac path to last export file |
| `goal` | Operator goal or null |
| `prompt_text` | Full prompt Explorer would send to Cursor |
| `repo_url` | Git remote (default lertivaint) |
| `starting_ref` | Git ref (default `main`) |

## Relay → Explorer

**Response JSON** (HTTP 200/201):

```json
{
  "agent_id": "bc-…",
  "agent_url": "https://cursor.com/agents/…"
}
```

On failure, return non-2xx or JSON `{ "error": "human-readable message" }`.

## Relay implementation sketch

1. Validate bearer token (optional).
2. Read `prompt_text`, `repo_url`, `starting_ref`.
3. `POST /v1/agents` with server-side `CURSOR_API_KEY`.
4. Return `agent_id` + `agent_url` (one-time view link is fine).

No reference Worker is bundled in this repo yet — deploy your endpoint and set `LERTIVAINT_CURSOR_AGENT_RELAY_URL` on the operator Mac.