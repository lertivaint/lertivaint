#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const wf = ".github/workflows/split-dry-run.yml";
if (!existsSync(wf)) {
  console.error("[split-dry-run] missing workflow");
  process.exit(1);
}

const text = readFileSync(wf, "utf8");
for (const needle of [
  "workflow_dispatch",
  "split-export-plan.mjs",
  "split-filter-repo-plan.mjs",
  "split-push-remote-plan.mjs",
]) {
  if (!text.includes(needle)) {
    console.error(`[split-dry-run] workflow missing ${needle}`);
    process.exit(1);
  }
}

console.log("[split-dry-run] workflow OK");
