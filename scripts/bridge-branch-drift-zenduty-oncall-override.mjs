#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-zenduty-oncall-override.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_ZENDUTY_ONCALL_OVERRIDE;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-zenduty-oncall-override] missing example");
  process.exit(1);
}

const override = JSON.parse(readFileSync(examplePath, "utf8"));
if (!override.team_id || !override.override_user) {
  console.error("[branch-drift-zenduty-oncall-override] example needs team_id + override_user");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-zenduty-oncall-override] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiKey = process.env.ZENDUTY_API_KEY;
if (dryRun || !apiKey) {
  console.error(
    `[branch-drift-zenduty-oncall-override] dry-run OK — team=${override.team_id}${apiKey ? "" : " (set ZENDUTY_API_KEY)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-zenduty-oncall-override] spike: on-call override payload validated");
