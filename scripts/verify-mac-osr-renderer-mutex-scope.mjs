#!/usr/bin/env node
/** Deferred navigate — renderer Mutex scope (paint_tick / poll deadlock önleme). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-renderer-mutex-scope-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes(`MAC_OSR_RENDERER_MUTEX_SCOPE_CONTRACT: &str = "${contract}"`)) {
  errors.push("lib.rs: MAC_OSR_RENDERER_MUTEX_SCOPE_CONTRACT");
}
if (!lib.includes("Uzun navigate_tab IPC sırasında renderer Mutex tutulmaz")) {
  errors.push("lib.rs: deferred navigate renderer lock scope comment");
}
if (!lib.includes("let plan: RendererSyncPlan = {")) {
  errors.push("lib.rs: renderer_sync_detached scoped plan block");
}
if (!lib.includes("deferred_renderer_sync_in_progress")) {
  errors.push("lib.rs: deferred_renderer_sync_in_progress");
}
if (!lib.includes("state.renderer.try_lock")) {
  errors.push("lib.rs: osr_paint_tick try_lock renderer");
}

if (errors.length) {
  console.error("verify-mac-osr-renderer-mutex-scope: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-renderer-mutex-scope: ok (${contract})`);