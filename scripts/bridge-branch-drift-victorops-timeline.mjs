#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-victorops-timeline.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_VICTOROPS_TIMELINE;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-victorops-timeline] missing example");
  process.exit(1);
}

const entry = JSON.parse(readFileSync(examplePath, "utf8"));
if (!entry.message || !entry.entity_id) {
  console.error("[branch-drift-victorops-timeline] example needs message + entity_id");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-victorops-timeline] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiId = process.env.VICTOROPS_API_ID;
const apiKey = process.env.VICTOROPS_API_KEY;
if (dryRun || !apiId || !apiKey) {
  console.error(
    `[branch-drift-victorops-timeline] dry-run OK — entity=${entry.entity_id}${apiId && apiKey ? "" : " (set VICTOROPS_API_ID + VICTOROPS_API_KEY)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-victorops-timeline] spike: timeline entry payload validated");
