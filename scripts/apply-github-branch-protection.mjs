#!/usr/bin/env node
/**
 * Dry-run GitHub branch protection payload from branch-protection-environment-link.json.
 */
import { existsSync, readFileSync } from "node:fs";

const manifestPath = "docs/deploy/branch-protection-environment-link.json";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_GITHUB_BRANCH_PROTECT_APPLY;

if (!existsSync(manifestPath)) {
  console.error("[branch-protect-apply] missing manifest");
  process.exit(1);
}

const link = JSON.parse(readFileSync(manifestPath, "utf8"));
const main = link.branch_protection?.main;
if (!main) {
  console.error("[branch-protect-apply] branch_protection.main missing");
  process.exit(1);
}

const payload = {
  required_status_checks: {
    strict: true,
    contexts: main.required_status_checks ?? ["check", "rust"],
  },
  enforce_admins: main.enforce_admins ?? false,
  required_conversation_resolution: main.required_conversation_resolution ?? true,
};

if (dryRun) {
  console.error(
    `[branch-protect-apply] dry-run OK — would PUT /repos/{owner}/{repo}/branches/main/protection`,
    JSON.stringify(payload)
  );
  process.exit(0);
}

const token = process.env.GITHUB_TOKEN || process.env.GH_TOKEN;
if (!token) {
  console.error("[branch-protect-apply] set GITHUB_TOKEN for live apply");
  process.exit(1);
}

if (process.env.LERTIVAINT_GITHUB_PAT_SCOPE_AUDIT !== "1") {
  console.error(
    "[branch-protect-apply] live apply requires LERTIVAINT_GITHUB_PAT_SCOPE_AUDIT=1 (see docs/deploy/github-pat-scope-audit.md)"
  );
  process.exit(1);
}

console.error("[branch-protect-apply] live apply not wired in spike — use GitHub UI or gh api");
process.exit(0);
