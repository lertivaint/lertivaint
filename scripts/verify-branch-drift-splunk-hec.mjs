#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/bridge-branch-drift-splunk-hec.mjs",
  "docs/deploy/branch-drift-splunk-hec.example.json",
  "docs/deploy/branch-drift-splunk-hec.md",
]) {
  if (!existsSync(p)) {
    console.error(`[branch-drift-splunk-hec] missing ${p}`);
    process.exit(1);
  }
}

const wf = readFileSync(".github/workflows/branch-protection-sync.yml", "utf8");
if (!wf.includes("bridge-branch-drift-splunk-hec.mjs")) {
  console.error("[branch-drift-splunk-hec] workflow must run Splunk HEC dry-run");
  process.exit(1);
}

console.log("[branch-drift-splunk-hec] OK");
