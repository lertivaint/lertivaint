#!/usr/bin/env node
/**
 * Chrome P26 S133 — download shelf inert when side panel open.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P26.md", "utf8");
if (!doc.includes("**S133**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p26-s133: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("inert_download_shelf_stub")) {
  console.error("verify-shell-chrome-p26-s133: inert_download_shelf_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("CHROME_SIDE_PANEL_INERT_TARGETS") ||
  !chrome.includes('"#download-shelf"') ||
  !chrome.includes('"#download-shelf-toolbar"')
) {
  console.error("verify-shell-chrome-p26-s133: inert targets incomplete");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P26 S133") || !spec.includes("#download-shelf")) {
  console.error("verify-shell-chrome-p26-s133: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s133_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p26-s133: ok");