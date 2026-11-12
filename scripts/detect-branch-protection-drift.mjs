#!/usr/bin/env node
import { spawnSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";

const manifestPath = "docs/deploy/branch-protection-environment-link.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_PROTECT_DRIFT_DETECT;

if (!existsSync(manifestPath)) {
  console.error("[branch-drift] missing manifest");
  process.exit(1);
}

const link = JSON.parse(readFileSync(manifestPath, "utf8"));
const expected = link.branch_protection?.main?.required_status_checks ?? ["check", "rust"];

const repo = process.env.GITHUB_REPOSITORY;
if (dryRun || !repo?.includes("/")) {
  console.error(
    `[branch-drift] dry-run OK — expected contexts: ${expected.join(", ")}`
  );
  process.exit(0);
}

const [owner, name] = repo.split("/");
const result = spawnSync(
  "gh",
  ["api", `repos/${owner}/${name}/branches/main/protection`],
  { encoding: "utf8", env: process.env }
);

if (result.status !== 0) {
  console.error(
    `[branch-drift] gh api GET failed: ${(result.stderr || result.stdout || "").trim()}`
  );
  process.exit(result.status ?? 1);
}

let remote;
try {
  remote = JSON.parse(result.stdout);
} catch {
  console.error("[branch-drift] invalid protection JSON");
  process.exit(1);
}

const contexts =
  remote.required_status_checks?.contexts ??
  remote.required_status_checks?.checks?.map((c) => c.context) ??
  [];

const missing = expected.filter((c) => !contexts.includes(c));
if (missing.length) {
  console.error(`[branch-drift] DRIFT missing contexts: ${missing.join(", ")}`);
  process.exit(1);
}

console.error("[branch-drift] OK — no drift");
