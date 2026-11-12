#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/grafana/branch-drift-alert.example.yaml";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_GRAFANA_ALERT;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-grafana] missing example");
  process.exit(1);
}

const yaml = readFileSync(examplePath, "utf8");
if (!yaml.includes("LertivaintBranchProtectionDrift")) {
  console.error("[branch-drift-grafana] example must define drift alert");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-grafana] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const url = process.env.LERTIVAINT_GRAFANA_CONTACT_API_URL;
if (dryRun || !url) {
  console.error(
    `[branch-drift-grafana] dry-run OK — would provision drift alert rules${url ? "" : " (set LERTIVAINT_GRAFANA_CONTACT_API_URL)"}`
  );
  process.exit(0);
}

if (process.env.LERTIVAINT_GRAFANA_ORG_APPLY_GATE !== "1") {
  console.error(
    "[branch-drift-grafana] live provision requires LERTIVAINT_GRAFANA_ORG_APPLY_GATE=1"
  );
  process.exit(1);
}

console.error("[branch-drift-grafana] spike: alert rule bundle validated for apply");
