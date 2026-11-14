#!/usr/bin/env node
/**
 * Chrome P15 S100 — yan panel ARIA başlangıç.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P15.md", "utf8");
if (!doc.includes("**S100**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p15-s100: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("side_panel_a11y_init_stub")) {
  console.error("verify-shell-chrome-p15-s100: side_panel_a11y_init_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("initChromeSidePanelA11y") || !chrome.includes("initChromeSidePanels")) {
  console.error("verify-shell-chrome-p15-s100: init hook missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P15 S100") || !spec.includes("init_side_panel_a11y")) {
  console.error("verify-shell-chrome-p15-s100: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s100_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p15-s100: ok");
