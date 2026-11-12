#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/bridge-branch-drift-datadog-events.mjs",
  "docs/deploy/branch-drift-datadog-events.example.json",
  "docs/deploy/branch-drift-datadog-events.md",
]) {
  if (!existsSync(p)) {
    console.error(`[branch-drift-datadog] missing ${p}`);
    process.exit(1);
  }
}

const wf = readFileSync(".github/workflows/branch-protection-sync.yml", "utf8");
if (!wf.includes("bridge-branch-drift-datadog-events.mjs")) {
  console.error("[branch-drift-datadog] workflow must run Datadog dry-run");
  process.exit(1);
}

console.log("[branch-drift-datadog] OK");
