#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-incidentio-timeline-note.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_INCIDENTIO_TIMELINE_NOTE;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-incidentio-timeline-note] missing example");
  process.exit(1);
}

const note = JSON.parse(readFileSync(examplePath, "utf8"));
if (!note.incident_id || !note.message) {
  console.error("[branch-drift-incidentio-timeline-note] example needs incident_id + message");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-incidentio-timeline-note] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiKey = process.env.INCIDENT_IO_API_KEY;
const apiUrl = process.env.INCIDENT_IO_API_URL;
if (dryRun || !apiKey || !apiUrl) {
  console.error(
    `[branch-drift-incidentio-timeline-note] dry-run OK — incident=${note.incident_id}${apiKey && apiUrl ? "" : " (set INCIDENT_IO_API_KEY + INCIDENT_IO_API_URL)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-incidentio-timeline-note] spike: timeline note payload validated");
