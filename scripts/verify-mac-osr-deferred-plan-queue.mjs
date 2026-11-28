#!/usr/bin/env node
/** Deferred navigate plan refresh + stale apply (#1393). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-deferred-plan-queue-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes(`MAC_OSR_DEFERRED_PLAN_QUEUE_CONTRACT: &str = "${contract}"`)) {
  errors.push("lib.rs: MAC_OSR_DEFERRED_PLAN_QUEUE_CONTRACT");
}
for (const needle of [
  "refresh_renderer_sync_plan_from_shell",
  "shell_web_location_matches_plan",
  "queue_deferred_renderer_sync_rerun",
  "deferred-navigate-stale-apply",
  "shell-deferred-nav-aborted",
  "clear_orphan_deferred_nav_diag_on_boot",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: missing ${needle}`);
  }
}

if (errors.length) {
  console.error("verify-mac-osr-deferred-plan-queue: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-deferred-plan-queue: ok (${contract})`);