#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/apply-branch-drift-grafana-alert.mjs",
  "docs/grafana/branch-drift-alert.example.yaml",
  "docs/deploy/branch-drift-grafana-alert.md",
]) {
  if (!existsSync(p)) {
    console.error(`[branch-drift-grafana] missing ${p}`);
    process.exit(1);
  }
}

const wf = readFileSync(".github/workflows/branch-protection-sync.yml", "utf8");
if (!wf.includes("apply-branch-drift-grafana-alert.mjs")) {
  console.error("[branch-drift-grafana] workflow must run alert apply dry-run");
  process.exit(1);
}

console.log("[branch-drift-grafana] OK");
