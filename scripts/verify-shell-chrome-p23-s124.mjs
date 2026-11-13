#!/usr/bin/env node
/**
 * Chrome P23 S124 — html side panel open flag.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P23.md", "utf8");
if (!doc.includes("**S124**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p23-s124: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("side_panel_open_flag_stub")) {
  console.error("verify-shell-chrome-p23-s124: side_panel_open_flag_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("syncChromeSidePanelOpenFlag") ||
  !chrome.includes("dataset.chromeSidePanelOpen")
) {
  console.error("verify-shell-chrome-p23-s124: open flag sync missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P23 S124") || !spec.includes("data-chrome-side-panel-open")) {
  console.error("verify-shell-chrome-p23-s124: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s124_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p23-s124: ok");
