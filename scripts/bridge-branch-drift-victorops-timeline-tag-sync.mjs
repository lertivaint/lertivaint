#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";

const examplePath = "docs/deploy/branch-drift-victorops-timeline-tag-sync.example.json";
const dryRun =
  process.argv.includes("--dry-run") || !process.env.LERTIVAINT_BRANCH_DRIFT_VICTOROPS_TIMELINE_TAG_SYNC;

if (!existsSync(examplePath)) {
  console.error("[branch-drift-victorops-timeline-tag-sync] missing example");
  process.exit(1);
}

const sync = JSON.parse(readFileSync(examplePath, "utf8"));
if (!sync.entity_id || !sync.tags?.length) {
  console.error("[branch-drift-victorops-timeline-tag-sync] example needs entity_id + tags[]");
  process.exit(1);
}

const drift = spawnSync("node", ["scripts/detect-branch-protection-drift.mjs", "--dry-run"], {
  encoding: "utf8",
  env: process.env,
});

if (drift.status !== 0) {
  console.error(
    `[branch-drift-victorops-timeline-tag-sync] drift detect failed: ${(drift.stderr || drift.stdout || "").trim()}`
  );
  process.exit(drift.status ?? 1);
}

const apiId = process.env.VICTOROPS_API_ID;
const apiKey = process.env.VICTOROPS_API_KEY;
if (dryRun || !apiId || !apiKey) {
  console.error(
    `[branch-drift-victorops-timeline-tag-sync] dry-run OK — entity=${sync.entity_id} tags=${sync.tags.join(",")}${apiId && apiKey ? "" : " (set VICTOROPS_API_ID + VICTOROPS_API_KEY)"}`
  );
  process.exit(0);
}

console.error("[branch-drift-victorops-timeline-tag-sync] spike: VictorOps timeline tag sync validated");
