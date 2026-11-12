#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-statuspage-component.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_STATUSPAGE_COMPONENT;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-statuspage-component] missing example");
  process.exit(1);
}

const component = JSON.parse(readFileSync(examplePath, "utf8"));
if (!component.component_id || !component.status) {
  console.error("[branch-drift-statuspage-component] example needs component_id + status");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-statuspage-component] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiKey = process.env.STATUSPAGE_API_KEY;
const pageId = process.env.STATUSPAGE_PAGE_ID;
if (dryRun || !apiKey || !pageId) {
  console.error(
    `[branch-drift-statuspage-component] dry-run OK — component=${component.component_id} status=${component.status}${apiKey && pageId ? "" : " (set STATUSPAGE_API_KEY + STATUSPAGE_PAGE_ID)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-statuspage-component] spike: component update payload validated");
