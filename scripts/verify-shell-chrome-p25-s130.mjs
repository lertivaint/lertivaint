#!/usr/bin/env node
/**
 * Chrome P25 S130 — bookmark-bar inert when side panel open.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P25.md", "utf8");
if (!doc.includes("**S130**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p25-s130: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("inert_bookmark_bar_stub")) {
  console.error("verify-shell-chrome-p25-s130: inert_bookmark_bar_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("CHROME_SIDE_PANEL_INERT_TARGETS") ||
  !chrome.includes('"#bookmark-bar"')
) {
  console.error("verify-shell-chrome-p25-s130: inert targets incomplete");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P25 S130") || !spec.includes("#bookmark-bar")) {
  console.error("verify-shell-chrome-p25-s130: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s130_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p25-s130: ok");