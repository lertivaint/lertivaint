#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

if (!existsSync("scripts/apply-github-branch-protection.mjs")) {
  console.error("[branch-protect-api] apply script missing");
  process.exit(1);
}

const wf = ".github/workflows/branch-protection-sync.yml";
if (!existsSync(wf)) {
  console.error("[branch-protect-api] workflow missing");
  process.exit(1);
}

const text = readFileSync(wf, "utf8");
if (!text.includes("apply-github-branch-protection")) {
  console.error("[branch-protect-api] workflow must run apply script");
  process.exit(1);
}

const apply = readFileSync("scripts/apply-github-branch-protection.mjs", "utf8");
if (!apply.includes("spawnSync") || !apply.includes("gh")) {
  console.error("[branch-protect-api] apply must call gh api");
  process.exit(1);
}

console.log("[branch-protect-api] OK");
