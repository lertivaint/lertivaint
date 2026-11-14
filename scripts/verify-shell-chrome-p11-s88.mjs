#!/usr/bin/env node
/**
 * Chrome P11 S88 — yan panel kapanınca toolbar odak.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P11.md", "utf8");
if (!doc.includes("**S88**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p11-s88: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("side_panel_close_focus_toggle_stub")) {
  console.error("verify-shell-chrome-p11-s88: side_panel_close_focus_toggle_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("focusChromeSidePanelToggle") ||
  !chrome.includes("focusChromeSidePanelToggle(id)")
) {
  console.error("verify-shell-chrome-p11-s88: focus-on-close handler missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P11 S88") || !spec.includes("#history-panel-toggle")) {
  console.error("verify-shell-chrome-p11-s88: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s88_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p11-s88: ok");
