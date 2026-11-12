#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/route-branch-drift-pagerduty.mjs",
  "docs/deploy/branch-drift-pagerduty.example.json",
  "docs/deploy/branch-drift-pagerduty.md",
]) {
  if (!existsSync(p)) {
    console.error(`[branch-drift-pagerduty] missing ${p}`);
    process.exit(1);
  }
}

const wf = readFileSync(".github/workflows/branch-protection-sync.yml", "utf8");
if (!wf.includes("route-branch-drift-pagerduty.mjs")) {
  console.error("[branch-drift-pagerduty] workflow must run pagerduty dry-run");
  process.exit(1);
}

console.log("[branch-drift-pagerduty] OK");
