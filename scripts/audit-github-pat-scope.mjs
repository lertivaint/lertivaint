#!/usr/bin/env node
/**
 * Dry-run PAT scope checklist for branch protection API (spike).
 */
import { existsSync, readFileSync } from "node:fs";

const doc = "docs/deploy/github-pat-scope-audit.md";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_GITHUB_PAT_SCOPE_AUDIT;

if (!existsSync(doc)) {
  console.error("[pat-scope-audit] missing doc");
  process.exit(1);
}

const manifest = JSON.parse(
  readFileSync("docs/deploy/github-pat-scope-audit.json", "utf8")
);
for (const scope of manifest.required_scopes ?? []) {
  if (!scope) {
    console.error("[pat-scope-audit] invalid manifest");
    process.exit(1);
  }
}

if (dryRun) {
  console.error(
    `[pat-scope-audit] dry-run OK — required scopes: ${(manifest.required_scopes ?? []).join(", ")}`
  );
  process.exit(0);
}

const token = process.env.GITHUB_TOKEN || process.env.GH_TOKEN;
if (!token) {
  console.error("[pat-scope-audit] set GITHUB_TOKEN to validate scopes (spike skips live call)");
  process.exit(1);
}

console.error("[pat-scope-audit] scope audit recorded (spike — no GitHub API call)");
process.exit(0);
