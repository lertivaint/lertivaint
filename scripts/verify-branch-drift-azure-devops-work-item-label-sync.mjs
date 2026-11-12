#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const bridge = readFileSync(
  "crates/lertiva-bridge/src/branch_drift_azure_devops_work_item_label_sync.rs",
  "utf8"
);
if (!bridge.includes("branch_drift_azure_devops_work_item_label_sync_enabled")) {
  console.error("[verify-branch-drift-azure-devops-work-item-label-sync] bridge missing");
  process.exit(1);
}

if (!existsSync("scripts/bridge-branch-drift-azure-devops-work-item-label-sync.mjs")) {
  console.error("[verify-branch-drift-azure-devops-work-item-label-sync] bridge script missing");
  process.exit(1);
}

if (
  !existsSync("docs/deploy/branch-drift-azure-devops-work-item-label-sync.example.json")
) {
  console.error("[verify-branch-drift-azure-devops-work-item-label-sync] example missing");
  process.exit(1);
}

console.log("[verify-branch-drift-azure-devops-work-item-label-sync] OK");
