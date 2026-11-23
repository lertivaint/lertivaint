#!/usr/bin/env node
/**
 * Dev-only sidecar for Explorer option D (shell-cursor-mcp-local-v1).
 * Binds loopback; writes last payload for Cursor Desktop / manual copy.
 *
 *   node scripts/mcp-local-bridge.mjs
 *   curl -s -X POST http://127.0.0.1:9780/lertivaint/explorer-operator \
 *     -H 'Content-Type: application/json' -d '{"contract":"shell-cursor-mcp-local-v1"}'
 */
import http from "node:http";
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const CONTRACT = "shell-cursor-mcp-local-v1";
const HOST = process.env.LERTIVAINT_MCP_BRIDGE_HOST ?? "127.0.0.1";
const PORT = Number(process.env.LERTIVAINT_MCP_BRIDGE_PORT ?? "9780");
const ROUTE = "/lertivaint/explorer-operator";
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const outDir = path.join(root, ".local");
const lastPath = path.join(outDir, "explorer-mcp-bridge-last.json");

function sendJson(res, status, body) {
  const text = JSON.stringify(body);
  res.writeHead(status, {
    "Content-Type": "application/json",
    "Content-Length": Buffer.byteLength(text),
  });
  res.end(text);
}

const server = http.createServer((req, res) => {
  if (req.method === "GET" && req.url === "/health") {
    sendJson(res, 200, { ok: true, contract: CONTRACT });
    return;
  }
  if (req.method !== "POST" || req.url !== ROUTE) {
    sendJson(res, 404, { error: "not found" });
    return;
  }
  const chunks = [];
  req.on("data", (c) => chunks.push(c));
  req.on("end", () => {
    let body;
    try {
      body = JSON.parse(Buffer.concat(chunks).toString("utf8") || "{}");
    } catch {
      sendJson(res, 400, { error: "invalid JSON" });
      return;
    }
    if (body.contract !== CONTRACT) {
      sendJson(res, 400, {
        error: `expected contract ${CONTRACT}`,
      });
      return;
    }
    fs.mkdirSync(outDir, { recursive: true });
    const record = {
      received_at: new Date().toISOString(),
      ...body,
    };
    fs.writeFileSync(lastPath, JSON.stringify(record, null, 2));
    const tools = Array.isArray(body.suggested_tools) ? body.suggested_tools : [];
    sendJson(res, 200, {
      message: `saved ${lastPath}`,
      tools,
    });
  });
});

server.listen(PORT, HOST, () => {
  console.error(`mcp-local-bridge: http://${HOST}:${PORT}${ROUTE}`);
  console.error(`mcp-local-bridge: last payload ${lastPath}`);
});