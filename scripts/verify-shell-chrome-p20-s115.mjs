#!/usr/bin/env node
/**
 * Chrome P20 S115 — yan panel Tab tuzağı.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P20.md", "utf8");
if (!doc.includes("**S115**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p20-s115: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("side_panel_tab_trap_stub")) {
  console.error("verify-shell-chrome-p20-s115: side_panel_tab_trap_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("handleChromeSidePanelTabTrap") ||
  !chrome.includes("chromeSidePanelFocusables")
) {
  console.error("verify-shell-chrome-p20-s115: tab trap missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P20 S115") || !spec.includes("side_panel_tab_trap")) {
  console.error("verify-shell-chrome-p20-s115: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s115_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p20-s115: ok");
