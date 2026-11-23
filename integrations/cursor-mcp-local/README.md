# Localhost MCP bridge (option D, dev-only)

Explorer forwards the operator bundle to an HTTP listener on **loopback only**. Cursor Desktop MCP or a local sidecar can expose `shell_runtime_diag` and related invokes to the IDE in real time.

**Not for ship bundles** unless the operator explicitly sets env on a dev Mac. Cloud Agents never see this endpoint.

## Enable

```bash
launchctl setenv LERTIVAINT_CURSOR_MCP_LOCAL_URL "http://127.0.0.1:9780/lertivaint/explorer-operator"
# or
launchctl setenv LERTIVAINT_CURSOR_MCP_LOCAL_ENABLE 1
```

URL must start with `http://127.0.0.1`, `http://localhost`, or `http://[::1]`.

## POST body (`shell-cursor-mcp-local-v1`)

Includes `goal`, `bundle_path`, truncated `bundle_excerpt`, and `suggested_tools` (`shell_runtime_diag`, `shell_engine_status`, `shell_developer_hub_status`).

## Sidecar

This repo does not ship the listener — implement a tiny Node/Rust service that maps the payload to MCP tool calls in Cursor Desktop. See Cursor docs for MCP server setup.