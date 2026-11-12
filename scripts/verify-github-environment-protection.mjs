#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/environment-protection-rules.json",
  "docs/deploy/github-environment-protection.md",
]) {
  if (!existsSync(p)) {
    console.error(`[env-protection] missing ${p}`);
    process.exit(1);
  }
}

const rules = JSON.parse(readFileSync("docs/deploy/environment-protection-rules.json", "utf8"));
for (const env of ["production", "staging"]) {
  if (!rules[env]) {
    console.error(`[env-protection] missing rules for ${env}`);
    process.exit(1);
  }
}

const deploy = readFileSync(".github/workflows/deploy.yml", "utf8");
if (!deploy.includes("verify-github-environment-protection")) {
  console.error("[env-protection] deploy validate step missing");
  process.exit(1);
}

console.log("[env-protection] OK");
