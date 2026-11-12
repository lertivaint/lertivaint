#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/bridge-branch-drift-incidentio.mjs",
  "docs/deploy/branch-drift-incidentio.example.json",
  "docs/deploy/branch-drift-incidentio.md",
]) {
  if (!existsSync(p)) {
    console.error(`[branch-drift-incidentio] missing ${p}`);
    process.exit(1);
  }
}

const wf = readFileSync(".github/workflows/branch-protection-sync.yml", "utf8");
if (!wf.includes("bridge-branch-drift-incidentio.mjs")) {
  console.error("[branch-drift-incidentio] workflow must run incident.io dry-run");
  process.exit(1);
}

console.log("[branch-drift-incidentio] OK");
