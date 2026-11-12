#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-splunk-hec.example.json";
const dryRun =
  process.argv.includes("--dry-run") ||
  !process.env.LERTIVAINT_BRANCH_DRIFT_SPLUNK_HEC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-splunk-hec] missing example");
  process.exit(1);
}

const event = JSON.parse(readFileSync(examplePath, "utf8"));
if (!event.event || !event.sourcetype) {
  console.error("[branch-drift-splunk-hec] example needs event + sourcetype");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-splunk-hec] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const hecUrl = process.env.SPLUNK_HEC_URL;
const hecToken = process.env.SPLUNK_HEC_TOKEN;
if (dryRun || !hecUrl || !hecToken) {
  console.error(
    `[branch-drift-splunk-hec] dry-run OK — would POST HEC sourcetype=${event.sourcetype}${hecUrl && hecToken ? "" : " (set SPLUNK_HEC_URL + SPLUNK_HEC_TOKEN)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-splunk-hec] spike: Splunk HEC payload validated");
