#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-xmatters.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_XMATTERS_ROUTE;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-xmatters] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.recipient || !event.summary) {
  console.error("[branch-drift-xmatters] example needs recipient + summary");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-xmatters] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiKey = process.env.XMATTERS_API_KEY;
const baseUrl = process.env.XMATTERS_BASE_URL;
if (dryRun || !apiKey || !baseUrl) {
  console.error(
    `[branch-drift-xmatters] dry-run OK — would trigger recipient=${event.recipient}${apiKey && baseUrl ? "" : " (set XMATTERS_API_KEY + XMATTERS_BASE_URL)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-xmatters] spike: xMatters workflow payload validated");
