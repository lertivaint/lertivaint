#!/usr/bin/env node
/**
 * Chrome P17 S106 — yan panel aria-labelledby.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P17.md", "utf8");
if (!doc.includes("**S106**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p17-s106: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("side_panel_labelledby_stub")) {
  console.error("verify-shell-chrome-p17-s106: side_panel_labelledby_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("syncChromeSidePanelLabelledBy") ||
  !chrome.includes("history-panel-title")
) {
  console.error("verify-shell-chrome-p17-s106: labelledby sync missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P17 S106") || !spec.includes("history-panel-title")) {
  console.error("verify-shell-chrome-p17-s106: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s106_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p17-s106: ok");
