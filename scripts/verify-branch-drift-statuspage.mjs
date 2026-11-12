#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/update-branch-drift-statuspage.mjs",
  "docs/deploy/branch-drift-statuspage.example.json",
  "docs/deploy/branch-drift-statuspage.md",
]) {
  if (!existsSync(p)) {
    console.error(`[branch-drift-statuspage] missing ${p}`);
    process.exit(1);
  }
}

const wf = readFileSync(".github/workflows/branch-protection-sync.yml", "utf8");
if (!wf.includes("update-branch-drift-statuspage.mjs")) {
  console.error("[branch-drift-statuspage] workflow must run statuspage dry-run");
  process.exit(1);
}

console.log("[branch-drift-statuspage] OK");
