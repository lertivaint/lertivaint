#!/usr/bin/env node
/**
 * Static HTTP server for explorer-desktop UI (ES modules + Fluent fetch).
 */
import http from "node:http";
import fs from "node:fs";
import path from "node:path";

const root = path.resolve("apps/explorer-desktop/ui");
const port = Number(process.env.LERTIVAINT_UI_PORT || 4173);

const MIME = {
  ".html": "text/html; charset=utf-8",
  ".js": "text/javascript; charset=utf-8",
  ".css": "text/css; charset=utf-8",
  ".ftl": "text/plain; charset=utf-8",
  ".json": "application/json",
  ".webmanifest": "application/manifest+json",
  ".svg": "image/svg+xml",
};

const server = http.createServer((req, res) => {
  const urlPath = decodeURIComponent(new URL(req.url || "/", "http://x").pathname);
  const rel = urlPath === "/" ? "/index.html" : urlPath;
  const file = path.normalize(path.join(root, rel));
  if (!file.startsWith(root)) {
    res.writeHead(403);
    res.end("forbidden");
    return;
  }
  fs.readFile(file, (err, body) => {
    if (err) {
      res.writeHead(404);
      res.end("not found");
      return;
    }
    const ext = path.extname(file);
    res.writeHead(200, { "Content-Type": MIME[ext] || "application/octet-stream" });
    res.end(body);
  });
});

server.listen(port, "127.0.0.1", () => {
  process.stdout.write(`serve-explorer-ui: http://127.0.0.1:${port}\n`);
});
