#!/usr/bin/env node
/**
 * Chrome P18 S109 — yan panel aria-describedby.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P18.md", "utf8");
if (!doc.includes("**S109**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p18-s109: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("side_panel_describedby_stub")) {
  console.error("verify-shell-chrome-p18-s109: side_panel_describedby_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("syncChromeSidePanelDescribedBy") ||
  !chrome.includes("history-panel-desc")
) {
  console.error("verify-shell-chrome-p18-s109: describedby sync missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P18 S109") || !spec.includes("history-panel-desc")) {
  console.error("verify-shell-chrome-p18-s109: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s109_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p18-s109: ok");
