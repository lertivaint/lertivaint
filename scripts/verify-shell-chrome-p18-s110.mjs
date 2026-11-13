#!/usr/bin/env node
/**
 * Chrome P18 S110 — üç panel aria-describedby klavye turu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P18.md", "utf8");
if (!doc.includes("**S110**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p18-s110: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("describedby_tour_stub")) {
  console.error("verify-shell-chrome-p18-s110: describedby_tour_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (
  !spec.includes("P18 S110") ||
  !spec.includes("site-permissions-panel-desc") ||
  !spec.includes("shell-settings-panel-desc")
) {
  console.error("verify-shell-chrome-p18-s110: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s110_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p18-s110: ok");
