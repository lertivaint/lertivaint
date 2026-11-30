#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = readFileSync(
  join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const host = readFileSync(join(root, "crates/lertiva-bridge/src/host.rs"), "utf8");
const reset = readFileSync(
  join(root, "scripts/mac-explorer-reset-shell-state.sh"),
  "utf8",
);
const trace = readFileSync(
  join(root, "scripts/mac-explorer-launch-trace.sh"),
  "utf8",
);

if (!lib.includes("0.0.182-fix-cef-site-init-recover-7ba5")) {
  errors.push("EXPLORER_SHELL_FIX_WAVE 0.0.182");
}
for (const sym of [
  "deferred navigate site-cef-recover",
  "remove_site_cef_user_data_for_url",
  "deferred_navigation_untrusted_recoverable",
]) {
  if (!lib.includes(sym)) {
    errors.push(`lib.rs: ${sym}`);
  }
}
if (!host.includes("pub fn remove_site_cef_user_data_for_url")) {
  errors.push("host.rs: remove_site_cef_user_data_for_url");
}
if (!reset.includes("cef-sites")) {
  errors.push("reset-shell-state: cef-sites");
}
if (!trace.includes("APP_BUNDLE=")) {
  errors.push("launch-trace: APP_BUNDLE");
}

if (errors.length) {
  console.error("verify-cef-site-init-recover-7ba5:", errors.join("; "));
  process.exit(1);
}
console.log("verify-cef-site-init-recover-7ba5: ok");