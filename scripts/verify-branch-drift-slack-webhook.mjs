#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "scripts/notify-branch-drift-slack.mjs",
  "docs/deploy/branch-drift-slack-webhook.example.json",
  "docs/deploy/branch-drift-slack-webhook.md",
]) {
  if (!existsSync(p)) {
    console.error(`[branch-drift-slack] missing ${p}`);
    process.exit(1);
  }
}

const wf = readFileSync(".github/workflows/branch-protection-sync.yml", "utf8");
if (!wf.includes("notify-branch-drift-slack.mjs")) {
  console.error("[branch-drift-slack] workflow must run slack notify dry-run");
  process.exit(1);
}

console.log("[branch-drift-slack] OK");
