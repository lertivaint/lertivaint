#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/bridge-branch-drift-azure-monitor.mjs",
  "docs/deploy/branch-drift-azure-monitor.example.json",
  "docs/deploy/branch-drift-azure-monitor.md",
]) {
  if (!existsSync(p)) {
    console.error(`[branch-drift-azure] missing ${p}`);
    process.exit(1);
  }
}

const wf = readFileSync(".github/workflows/branch-protection-sync.yml", "utf8");
if (!wf.includes("bridge-branch-drift-azure-monitor.mjs")) {
  console.error("[branch-drift-azure] workflow must run Azure Monitor dry-run");
  process.exit(1);
}

console.log("[branch-drift-azure] OK");
