#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const rulesPath = "docs/deploy/environment-protection-rules.json";
if (!existsSync(rulesPath)) {
  console.error("[org-reviewers] rules missing");
  process.exit(1);
}

const rules = JSON.parse(readFileSync(rulesPath, "utf8"));
const production = rules.production;
if (!production || production.required_reviewers < 1) {
  console.error("[org-reviewers] production must require >= 1 reviewer");
  process.exit(1);
}

if (!existsSync("docs/deploy/org-reviewer-enforcement.md")) {
  console.error("[org-reviewers] enforcement doc missing");
  process.exit(1);
}

const deploy = readFileSync(".github/workflows/deploy.yml", "utf8");
if (!deploy.includes("environment: production") && !deploy.includes("matrix.environment")) {
  console.error("[org-reviewers] deploy must bind production environment");
  process.exit(1);
}

console.log("[org-reviewers] OK");
