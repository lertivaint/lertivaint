#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/bridge-branch-drift-dynatrace-events.mjs",
  "docs/deploy/branch-drift-dynatrace-events.example.json",
  "docs/deploy/branch-drift-dynatrace-events.md",
]) {
  if (!existsSync(p)) {
    console.error(`[branch-drift-dynatrace] missing ${p}`);
    process.exit(1);
  }
}

const wf = readFileSync(".github/workflows/branch-protection-sync.yml", "utf8");
if (!wf.includes("bridge-branch-drift-dynatrace-events.mjs")) {
  console.error("[branch-drift-dynatrace] workflow must run Dynatrace dry-run");
  process.exit(1);
}

console.log("[branch-drift-dynatrace] OK");
