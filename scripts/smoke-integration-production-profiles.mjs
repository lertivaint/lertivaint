#!/usr/bin/env node
/**
 * Profile-aware smoke: integration-production-server + renderer profile status + Prometheus.
 */
import { spawn } from "node:child_process";
import { execSync } from "node:child_process";
import { mkdtempSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";

const profiles = ["osr-e2e", "store-sigv4"];
const portBase = Number(process.env.LERTIVAINT_PRODUCTION_PROFILE_SMOKE_PORT ?? "19780");
const token = "smoke-profile-token";

execSync("cargo build -p integration-production-server", { stdio: "inherit" });

for (let i = 0; i < profiles.length; i += 1) {
  const profile = profiles[i];
  const port = String(portBase + i);
  const base = `http://127.0.0.1:${port}`;
  const dataRoot = mkdtempSync(join(tmpdir(), `lertivaint-profile-${profile}-`));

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
        LERTIVAINT_PRODUCTION_RENDERER_PROFILE: profile,
        LERTIVAINT_OSR_E2E_METRICS: "1",
      },
    }
  );

  let ready = false;
  const onData = (chunk) => {
    if (chunk.toString().includes("listening")) ready = true;
  };
  child.stderr.on("data", onData);
  child.stdout.on("data", onData);
  for (let t = 0; t < 60 && !ready; t += 1) await sleep(250);

  const headers = { Authorization: `Bearer ${token}` };
  const statusRes = await fetch(`${base}/v1/status/renderer-profile`, { headers });
  if (!statusRes.ok) {
    child.kill("SIGTERM");
    throw new Error(`profile ${profile} status HTTP ${statusRes.status}`);
  }
  const status = await statusRes.json();
  if (status.profile !== profile || !status.catalog_match || !status.osr_e2e_metrics) {
    child.kill("SIGTERM");
    throw new Error(`profile ${profile} status mismatch: ${JSON.stringify(status)}`);
  }

  const promRes = await fetch(`${base}/v1/metrics/prometheus`, { headers });
  if (!promRes.ok) {
    child.kill("SIGTERM");
    throw new Error(`profile ${profile} prometheus HTTP ${promRes.status}`);
  }
  const prom = await promRes.text();
  if (!prom.includes("lertivaint_osr_e2e_sigv4_presign_total")) {
    child.kill("SIGTERM");
    throw new Error(`profile ${profile} prometheus body missing counters`);
  }

  child.kill("SIGTERM");
  await sleep(200);
  console.log(`[smoke-profile] ${profile} OK`);
}

console.log("[smoke-profile] integration-production-server profiles OK");
