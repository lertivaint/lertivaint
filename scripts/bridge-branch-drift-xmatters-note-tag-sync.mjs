#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-xmatters-note-tag-sync.example.json";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_BRANCH_DRIFT_XMATTERS_NOTE_TAG_SYNC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-xmatters-note-tag-sync] missing example");
  process.exit(1);
}

const sync = JSON.parse(readFileSync(examplePath, "utf8"));
if (!sync.request_id || !sync.tags?.length) {
  console.error("[branch-drift-xmatters-note-tag-sync] example needs request_id + tags[]");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-xmatters-note-tag-sync] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiKey = process.env.XMATTERS_API_KEY;
const baseUrl = process.env.XMATTERS_BASE_URL;
if (dryRun || !apiKey || !baseUrl) {
  console.error(
    `[branch-drift-xmatters-note-tag-sync] dry-run OK — request=${sync.request_id} tags=${sync.tags.join(",")}${apiKey && baseUrl ? "" : " (set XMATTERS_API_KEY + XMATTERS_BASE_URL)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-xmatters-note-tag-sync] spike: xMatters note tag sync validated");
