#!/usr/bin/env node
/**
 * Smoke: integration-production-server with Bearer + LERTIVAINT_DATA_ROOT.
 */
import { spawn } from "node:child_process";
import { execSync } from "node:child_process";
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

const port = process.env.LERTIVAINT_PRODUCTION_SERVER_PORT ?? "19766";
const base = `http://127.0.0.1:${port}`;
const token = "smoke-prod-token";
const dataRoot = mkdtempSync(join(tmpdir(), "lertivaint-prod-"));

execSync("cargo build -p integration-production-server", { stdio: "inherit" });

const child = spawn(
  "cargo",
  ["run", "-p", "integration-production-server", "--quiet"],
  {
    stdio: ["ignore", "pipe", "pipe"],
    env: {
      ...process.env,
      LERTIVAINT_DATA_ROOT: dataRoot,
      LERTIVAINT_INTEGRATION_SERVER_TOKEN: token,
      LERTIVAINT_PRODUCTION_SERVER_BIND: "127.0.0.1",
      LERTIVAINT_PRODUCTION_SERVER_PORT: port,
    },
  }
);

let ready = false;
const onData = (chunk) => {
  const s = chunk.toString();
  if (s.includes("listening") || s.includes("integration-production")) {
    ready = true;
  }
};
child.stderr.on("data", onData);
child.stdout.on("data", onData);

for (let i = 0; i < 60 && !ready; i += 1) {
  await sleep(250);
}

const headers = { Authorization: `Bearer ${token}` };

const res = await fetch(`${base}/v1/graph?route=graph`, { headers });
if (!res.ok) {
  child.kill("SIGTERM");
  throw new Error(`production /v1/graph HTTP ${res.status}`);
}
const body = await res.json();
if (body.product?.product_id !== "lertiva-arc") {
  child.kill("SIGTERM");
  throw new Error("production graph missing product.lertiva-arc");
}

const bare = await fetch(`${base}/v1/doc?doc=42`);
if (bare.status !== 401) {
  child.kill("SIGTERM");
  throw new Error(`production expected 401 without Bearer, got ${bare.status}`);
}

child.kill("SIGTERM");
await sleep(300);
console.log("[smoke] integration-production-server OK");
