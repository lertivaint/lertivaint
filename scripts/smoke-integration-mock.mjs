#!/usr/bin/env node
/**
 * Spawn integration-mock-server briefly and assert Arc graph JSON (product + archives).
 */
import { spawn } from "node:child_process";
import { execSync } from "node:child_process";
import { setTimeout as sleep } from "node:timers/promises";

const port = process.env.LERTIVAINT_MOCK_SERVER_PORT ?? "19765";
const base = `http://127.0.0.1:${port}`;

execSync("cargo build -p integration-mock-server", { stdio: "inherit" });

const child = spawn(
  "cargo",
  ["run", "-p", "integration-mock-server", "--quiet"],
  {
    stdio: ["ignore", "pipe", "pipe"],
    env: { ...process.env, LERTIVAINT_MOCK_SERVER_PORT: port },
  }
);

let ready = false;
const onData = (chunk) => {
  const s = chunk.toString();
  if (s.includes("listening") || s.includes("[mock-server]")) {
    ready = true;
  }
};
child.stderr.on("data", onData);
child.stdout.on("data", onData);

for (let i = 0; i < 60 && !ready; i += 1) {
  await sleep(250);
}

const headers = {};
if (process.env.LERTIVAINT_MOCK_SERVER_TOKEN) {
  headers.Authorization = `Bearer ${process.env.LERTIVAINT_MOCK_SERVER_TOKEN}`;
}

const zipRes = await fetch(`${base}/v1/preview?archive=demo.zip`, { headers });
if (!zipRes.ok) {
  child.kill("SIGTERM");
  throw new Error(`mock /v1/preview HTTP ${zipRes.status}`);
}

const res = await fetch(`${base}/v1/graph?route=graph`, { headers });
if (!res.ok) {
  child.kill("SIGTERM");
  throw new Error(`mock /v1/graph HTTP ${res.status}`);
}
const body = await res.json();
if (body.product?.product_id !== "lertiva-arc") {
  child.kill("SIGTERM");
  throw new Error("mock graph missing product.lertiva-arc");
}
if (!Array.isArray(body.archive_links) || body.archive_links.length < 1) {
  child.kill("SIGTERM");
  throw new Error("mock graph missing archive_links");
}

const pageRes = await fetch(`${base}/v1/doc?doc=42`, { headers });
if (!pageRes.ok) {
  child.kill("SIGTERM");
  throw new Error(`mock /v1/doc HTTP ${pageRes.status}`);
}

child.kill("SIGTERM");
await sleep(300);
console.log("[smoke] integration-mock-server Zip/Arc/Page OK");
