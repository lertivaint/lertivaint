#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-sumo-logic.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_SUMO_LOGIC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-sumo] missing example");
  process.exit(1);
}

const payload = JSON.parse(readFileSync(examplePath, "utf8"));
if (!payload.sourceCategory || !payload.message) {
  console.error("[branch-drift-sumo] example needs sourceCategory + message");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-sumo] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const collectorUrl = process.env.SUMO_LOGIC_HTTP_COLLECTOR_URL;
if (dryRun || !collectorUrl) {
  console.error(
    `[branch-drift-sumo] dry-run OK — would POST sourceCategory=${payload.sourceCategory}${collectorUrl ? "" : " (set SUMO_LOGIC_HTTP_COLLECTOR_URL)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-sumo] spike: Sumo Logic payload validated");
