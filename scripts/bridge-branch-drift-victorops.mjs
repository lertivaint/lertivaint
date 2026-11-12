#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-victorops.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_VICTOROPS_ROUTE;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-victorops] missing example");
  process.exit(1);
}

const incident = JSON.parse(readFileSync(examplePath, "utf8"));
if (!incident.entity_id || !incident.message_type) {
  console.error("[branch-drift-victorops] example needs entity_id + message_type");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-victorops] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const routingKey = process.env.VICTOROPS_ROUTING_KEY;
if (dryRun || !routingKey) {
  console.error(
    `[branch-drift-victorops] dry-run OK — would route entity=${incident.entity_id} type=${incident.message_type}${routingKey ? "" : " (set VICTOROPS_ROUTING_KEY)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-victorops] spike: VictorOps route payload validated");
