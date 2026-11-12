#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-pagerduty.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_PAGERDUTY_ROUTE;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-pagerduty] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (event.routing_key === "REPLACE_ME" && !dryRun) {
  console.error("[branch-drift-pagerduty] set routing_key before live route");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-pagerduty] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const routingKey = process.env.PAGERDUTY_ROUTING_KEY;
if (dryRun || !routingKey) {
  console.error(
    `[branch-drift-pagerduty] dry-run OK — would POST Events API v2 severity=${event.payload?.severity ?? "warning"}${routingKey ? "" : " (set PAGERDUTY_ROUTING_KEY)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-pagerduty] spike: PagerDuty event payload validated");
