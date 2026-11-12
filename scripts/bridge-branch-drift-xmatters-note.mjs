#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-xmatters-note.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_XMATTERS_BRIDGE_NOTE;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-xmatters-note] missing example");
  process.exit(1);
}

const note = JSON.parse(readFileSync(examplePath, "utf8"));
if (!note.note_text || !note.request_id) {
  console.error("[branch-drift-xmatters-note] example needs note_text + request_id");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-xmatters-note] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiKey = process.env.XMATTERS_API_KEY;
const baseUrl = process.env.XMATTERS_BASE_URL;
if (dryRun || !apiKey || !baseUrl) {
  console.error(
    `[branch-drift-xmatters-note] dry-run OK — note request=${note.request_id}${apiKey && baseUrl ? "" : " (set XMATTERS_API_KEY + XMATTERS_BASE_URL)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-xmatters-note] spike: bridge note payload validated");
