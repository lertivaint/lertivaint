#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/split-filter-rehearsal.sh",
  "scripts/split-push-execute.sh",
  ".github/workflows/split-filter-rehearsal.yml",
  ".github/workflows/split-push-remote.yml",
]) {
  if (!existsSync(p)) {
    console.error(`[split-push-gate] missing ${p}`);
    process.exit(1);
  }
}

const pushWf = readFileSync(".github/workflows/split-push-remote.yml", "utf8");
if (!pushWf.includes("SPLIT_PUSH_TOKEN") || !pushWf.includes("inputs.confirm")) {
  console.error("[split-push-gate] push workflow missing guards");
  process.exit(1);
}

console.log("[split-push-gate] OK");
