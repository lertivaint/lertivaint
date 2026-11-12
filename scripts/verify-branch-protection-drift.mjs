#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-protection-drift.md",
  "scripts/detect-branch-protection-drift.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[branch-drift] missing ${p}`);
    process.exit(1);
  }
}

const wf = readFileSync(".github/workflows/branch-protection-sync.yml", "utf8");
if (!wf.includes("detect-branch-protection-drift")) {
  console.error("[branch-drift] workflow must run drift detect");
  process.exit(1);
}

console.log("[branch-drift] OK");
