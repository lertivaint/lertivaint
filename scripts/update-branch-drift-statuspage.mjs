#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-statuspage.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_STATUSPAGE_UPDATE;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-statuspage] missing example");
  process.exit(1);
}

const payload = JSON.parse(readFileSync(examplePath, "utf8"));
if (!payload.component_id || !payload.status) {
  console.error("[branch-drift-statuspage] example needs component_id + status");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-statuspage] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiKey = process.env.STATUSPAGE_API_KEY;
const pageId = process.env.STATUSPAGE_PAGE_ID;
if (dryRun || !apiKey || !pageId) {
  console.error(
    `[branch-drift-statuspage] dry-run OK — component=${payload.component_id} status=${payload.status}${apiKey && pageId ? "" : " (set STATUSPAGE_API_KEY + STATUSPAGE_PAGE_ID)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-statuspage] spike: component update payload validated");
