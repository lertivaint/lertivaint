#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/bridge-branch-drift-zenduty.mjs",
  "docs/deploy/branch-drift-zenduty.example.json",
  "docs/deploy/branch-drift-zenduty.md",
]) {
  if (!existsSync(p)) {
    console.error(`[branch-drift-zenduty] missing ${p}`);
    process.exit(1);
  }
}

const wf = readFileSync(".github/workflows/branch-protection-sync.yml", "utf8");
if (!wf.includes("bridge-branch-drift-zenduty.mjs")) {
  console.error("[branch-drift-zenduty] workflow must run Zenduty dry-run");
  process.exit(1);
}

console.log("[branch-drift-zenduty] OK");
