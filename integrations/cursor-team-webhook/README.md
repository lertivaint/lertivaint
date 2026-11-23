# Operator bundle webhook (option C)

Post a **summary + JSON excerpt** from Explorer to Slack or Linear without shipping Cursor or GitHub tokens in the `.app`.

## Explorer env

| Variable | Purpose |
|----------|---------|
| `LERTIVAINT_CURSOR_AGENT_WEBHOOK_URL` | Slack incoming webhook or Linear HTTP trigger URL |
| `LERTIVAINT_CURSOR_AGENT_WEBHOOK_KIND` | `slack` \| `linear` \| `generic` (default `generic`) |
| `LERTIVAINT_CURSOR_WEBHOOK_TOKEN` | Optional `Authorization: Bearer` for your gateway |

## Payload contract

`shell-cursor-agent-webhook-v1`

- **generic** — single JSON object with `goal`, `bundle_path`, `bundle_excerpt`
- **slack** — Slack message `text` + `blocks` (mrkdwn + fenced JSON)
- **linear** — `type: lertivaint-explorer-operator`, `title`, `description`

Full bundle remains on the Mac at `~/Library/Application Support/lertivaint/explorer-developer-cursor-bundle-last.json`.

## Optional response URL

If the webhook returns JSON with `url`, `open_url`, `thread_url`, or `agent_url`, Explorer opens it in the browser.

## Automation pattern

1. Slack message hits channel → human or bot forwards to Cursor.
2. Linear trigger → creates issue / notifies on-call → Cloud Agent subscription (Slack/Linear MCP) picks up context.

Ship build never stores webhook URL in repo — only `launchctl setenv` on the operator Mac.