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

## Sidecar (shipped dev script)

```bash
node scripts/mcp-local-bridge.mjs
# Explorer hub → MCP localhost (dev), or:
launchctl setenv LERTIVAINT_CURSOR_MCP_LOCAL_ENABLE 1
```

Last payload: `.local/explorer-mcp-bridge-last.json` (gitignored). Health: `GET http://127.0.0.1:9780/health`.

Wire Cursor Desktop MCP to read that file or extend the bridge to call your MCP server.