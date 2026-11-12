#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-newrelic-deployment-marker.md",
  "docs/deploy/branch-drift-newrelic-deployment-marker.example.json",
  "scripts/bridge-branch-drift-newrelic-deployment-marker.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-newrelic-deployment-marker] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync(
  "crates/lertiva-bridge/src/branch_drift_newrelic_deployment_marker.rs",
  "utf8"
);
if (!bridge.includes("branch_drift_newrelic_deployment_marker_enabled")) {
  console.error("[verify-branch-drift-newrelic-deployment-marker] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-newrelic-deployment-marker] OK");
