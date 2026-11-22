#!/usr/bin/env node
/** Cursor Cloud Agent operatör paketi — kabuk export + verify zinciri. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const boot = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-fluidity-diag-boot.js"),
  "utf8",
);

const required = [
  'SHELL_DEVELOPER_CURSOR_BUNDLE_CONTRACT: &str = "shell-developer-cursor-bundle-v1"',
  "fn shell_developer_cursor_bundle",
  "fn shell_export_developer_cursor_bundle_json",
  "explorer-developer-cursor-bundle-last.json",
  "devtools-console-readonly",
  "renderer-exited-concurrent-smoke",
  "parity_gaps",
  "verify_commands",
];

for (const needle of required) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: missing ${needle}`);
  }
}

if (!boot.includes("shell_export_developer_cursor_bundle_json")) {
  errors.push("shell-fluidity-diag-boot.js: cursor bundle invoke");
}

if (errors.length) {
  console.error("verify-shell-developer-cursor-bundle: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
execSync("node scripts/verify-shell-developer-hub.mjs", { stdio: "inherit", cwd: root });

console.log("verify-shell-developer-cursor-bundle: ok");