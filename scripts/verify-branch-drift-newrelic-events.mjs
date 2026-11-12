#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/bridge-branch-drift-newrelic-events.mjs",
  "docs/deploy/branch-drift-newrelic-events.example.json",
  "docs/deploy/branch-drift-newrelic-events.md",
]) {
  if (!existsSync(p)) {
    console.error(`[branch-drift-newrelic] missing ${p}`);
    process.exit(1);
  }
}

const wf = readFileSync(".github/workflows/branch-protection-sync.yml", "utf8");
if (!wf.includes("bridge-branch-drift-newrelic-events.mjs")) {
  console.error("[branch-drift-newrelic] workflow must run New Relic dry-run");
  process.exit(1);
}

console.log("[branch-drift-newrelic] OK");
