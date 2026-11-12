#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/github-pat-scope-audit.md",
  "docs/deploy/github-pat-scope-audit.json",
  "scripts/audit-github-pat-scope.mjs",
]) {
  if (!existsSync(p)) {
    console.error(`[pat-scope] missing ${p}`);
    process.exit(1);
  }
}

const apply = readFileSync("scripts/apply-github-branch-protection.mjs", "utf8");
if (!apply.includes("LERTIVAINT_GITHUB_PAT_SCOPE_AUDIT")) {
  console.error("[pat-scope] branch protect apply must enforce audit gate");
  process.exit(1);
}

console.log("[pat-scope] OK");
