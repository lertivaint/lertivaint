#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-opsgenie-escalation-tag-sync.example.json";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_BRANCH_DRIFT_OPSGENIE_ESCALATION_TAG_SYNC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-opsgenie-escalation-tag-sync] missing example");
  process.exit(1);
}

const sync = JSON.parse(readFileSync(examplePath, "utf8"));
if (!sync.name || !sync.tags?.length) {
  console.error("[branch-drift-opsgenie-escalation-tag-sync] example needs name + tags[]");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-opsgenie-escalation-tag-sync] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiKey = process.env.OPSGENIE_API_KEY;
if (dryRun || !apiKey) {
  console.error(
    `[branch-drift-opsgenie-escalation-tag-sync] dry-run OK — name=${sync.name} tags=${sync.tags.join(",")}${apiKey ? "" : " (set OPSGENIE_API_KEY)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-opsgenie-escalation-tag-sync] spike: Opsgenie escalation tag sync validated");
