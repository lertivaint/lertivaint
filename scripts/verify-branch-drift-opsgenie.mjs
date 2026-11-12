#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/bridge-branch-drift-opsgenie.mjs",
  "docs/deploy/branch-drift-opsgenie.example.json",
  "docs/deploy/branch-drift-opsgenie.md",
]) {
  if (!existsSync(p)) {
    console.error(`[branch-drift-opsgenie] missing ${p}`);
    process.exit(1);
  }
}

const wf = readFileSync(".github/workflows/branch-protection-sync.yml", "utf8");
if (!wf.includes("bridge-branch-drift-opsgenie.mjs")) {
  console.error("[branch-drift-opsgenie] workflow must run opsgenie bridge dry-run");
  process.exit(1);
}

console.log("[branch-drift-opsgenie] OK");
