#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/deploy/branch-protection-environment-link.json",
  "docs/deploy/branch-protection-environment-link.md",
  "docs/deploy/environment-protection-rules.json",
]) {
  if (!existsSync(p)) {
    console.error(`[branch-link] missing ${p}`);
    process.exit(1);
  }
}

const link = JSON.parse(
  readFileSync("docs/deploy/branch-protection-environment-link.json", "utf8")
);
if (!link.branch_protection?.main || !link.deployment_environments?.production) {
  console.error("[branch-link] invalid manifest");
  process.exit(1);
}
if (link.environment_protection_ref !== "docs/deploy/environment-protection-rules.json") {
  console.error("[branch-link] environment ref mismatch");
  process.exit(1);
}

const deploy = readFileSync(".github/workflows/deploy.yml", "utf8");
if (!deploy.includes("verify-branch-protection-environment-link")) {
  console.error("[branch-link] deploy validate step missing");
  process.exit(1);
}

console.log("[branch-link] OK");
