#!/usr/bin/env node
/**
 * Chrome P6 S52 — P5 kısayolları klavye turu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P6.md", "utf8");
if (!doc.includes("**S52**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p6-s52: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 39) {
  console.error("verify-shell-chrome-p6-s52: expected persist >= v39");
  process.exit(1);
}
if (lib.includes("keyboard_tour_p6_stub")) {
  console.error("verify-shell-chrome-p6-s52: keyboard_tour_p6_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
for (const needle of [
  "P6 S52",
  'Control+j',
  "focus_download_shelf",
  'Control+h',
  "Control+Shift+j",
  "shell_download_active_tab",
]) {
  if (!spec.includes(needle)) {
    console.error(`verify-shell-chrome-p6-s52: spec missing ${needle}`);
    process.exit(1);
  }
}

execSync("cargo test -p lertiva-shell s52_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p6-s52: ok");
