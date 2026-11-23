# Cursor operator bundle via GitHub issue (option B)

Explorer posts the developer bundle as a **issue comment** on a private operator issue. Mention `@cursor` so Cloud Agents that watch the repo can pick up the thread.

## Operator env (Mac GUI)

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_GITHUB_PAT` or `LERTIVAINT_GITHUB_PAT_FILE` | Fine-grained PAT with Issues read/write |
| `LERTIVAINT_CURSOR_AGENT_GITHUB_ISSUE` | Numeric issue number (e.g. locked operator thread) |
| `LERTIVAINT_CURSOR_AGENT_GITHUB_REPO` | Default `lertivaint/lertivaint` |

## Comment contract

Marker: `shell-cursor-agent-github-issue-v1` (HTML comment at top).

Body includes operator goal, Mac bundle path, collapsible JSON (truncated at ~60k chars).

## Limits

- GitHub rate limits apply; use a dedicated low-traffic issue.
- Do not commit PATs; same `launchctl setenv` pattern as option E.

## vs options A / E

| Option | Secret location | Trigger |
|--------|-----------------|---------|
| A relay | Relay server | HTTP POST → agent URL |
| B GitHub | Operator PAT file | Issue comment → `@cursor` |
| E direct | `CURSOR_API_KEY` | `POST /v1/agents` |