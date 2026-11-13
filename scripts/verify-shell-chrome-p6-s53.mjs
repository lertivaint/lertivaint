#!/usr/bin/env node
/**
 * Chrome P6 S53 — Ctrl+W / Ctrl+, klavye turu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P6.md", "utf8");
if (!doc.includes("**S53**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p6-s53: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("keyboard_tour_s53_stub")) {
  console.error("verify-shell-chrome-p6-s53: keyboard_tour_s53_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
for (const needle of [
  "S52–S53",
  "Control+w",
  "Control+,",
  "shell-settings-panel",
]) {
  if (!spec.includes(needle)) {
    console.error(`verify-shell-chrome-p6-s53: spec missing ${needle}`);
    process.exit(1);
  }
}

execSync("cargo test -p lertiva-shell s53_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p6-s53: ok");
