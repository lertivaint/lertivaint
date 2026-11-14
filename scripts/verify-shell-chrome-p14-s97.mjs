#!/usr/bin/env node
/**
 * Chrome P14 S97 — birleşik yan panel ARIA senkronu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P14.md", "utf8");
if (!doc.includes("**S97**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p14-s97: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("side_panel_a11y_sync_stub")) {
  console.error("verify-shell-chrome-p14-s97: side_panel_a11y_sync_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("syncChromeSidePanelA11y") ||
  !chrome.includes("syncChromeSidePanelAriaHidden")
) {
  console.error("verify-shell-chrome-p14-s97: unified a11y sync missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P14 S97") || !spec.includes("sync_side_panel_a11y")) {
  console.error("verify-shell-chrome-p14-s97: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s97_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p14-s97: ok");
