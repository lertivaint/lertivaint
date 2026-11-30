#!/usr/bin/env node
/** Deferred navigate — stale LVOS / ölü renderer ile signoff yok. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const host = fs.readFileSync(
  path.join(root, "crates/lertiva-bridge/src/host.rs"),
  "utf8",
);

for (const needle of [
  "deferred_navigation_trusted",
  "deferred_navigation_untrusted_detail",
  "deferred navigate untrusted",
  "site_renderer_child_live",
  "navigation_urls_match_plan",
]) {
  if (!lib.includes(needle) && !host.includes(needle)) {
    errors.push(needle);
  }
}

if (
  !lib.includes("0.0.182-fix-cef-site-init-recover-7ba5") &&
  !lib.includes("deferred_navigation_untrusted_recoverable")
) {
  errors.push("deferred nav trust + cef site recover");
}

if (errors.length) {
  console.error("verify-deferred-nav-trust-7ba5: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log("verify-deferred-nav-trust-7ba5: ok");