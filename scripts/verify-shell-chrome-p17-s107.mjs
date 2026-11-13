#!/usr/bin/env node
/**
 * Chrome P17 S107 — üç panel aria-labelledby klavye turu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P17.md", "utf8");
if (!doc.includes("**S107**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p17-s107: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("labelledby_tour_stub")) {
  console.error("verify-shell-chrome-p17-s107: labelledby_tour_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (
  !spec.includes("P17 S107") ||
  !spec.includes("site-permissions-panel-title") ||
  !spec.includes("shell-settings-panel-title")
) {
  console.error("verify-shell-chrome-p17-s107: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s107_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p17-s107: ok");
