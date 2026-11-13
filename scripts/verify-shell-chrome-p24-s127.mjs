#!/usr/bin/env node
/**
 * Chrome P24 S127 — find-bar inert when side panel open.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P24.md", "utf8");
if (!doc.includes("**S127**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p24-s127: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("inert_find_bar_stub")) {
  console.error("verify-shell-chrome-p24-s127: inert_find_bar_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("CHROME_SIDE_PANEL_INERT_TARGETS") ||
  !chrome.includes('"#find-bar"')
) {
  console.error("verify-shell-chrome-p24-s127: inert targets incomplete");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P24 S127") || !spec.includes("#find-bar")) {
  console.error("verify-shell-chrome-p24-s127: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s127_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p24-s127: ok");
