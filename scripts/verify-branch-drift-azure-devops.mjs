#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-drift-azure-devops.md",
  "docs/deploy/branch-drift-azure-devops.example.json",
  "scripts/bridge-branch-drift-azure-devops.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[verify-branch-drift-azure-devops] missing ${p}`);
    process.exit(1);
  }
}

const bridge = readFileSync("crates/lertiva-bridge/src/branch_drift_azure_devops.rs", "utf8");
if (!bridge.includes("branch_drift_azure_devops_work_item_enabled")) {
  console.error("[verify-branch-drift-azure-devops] bridge module incomplete");
  process.exit(1);
}

console.log("[verify-branch-drift-azure-devops] OK");
