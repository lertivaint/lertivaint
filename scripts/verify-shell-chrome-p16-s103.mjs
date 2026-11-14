#!/usr/bin/env node
/**
 * Chrome P16 S103 — yan panel dialog rolü.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P16.md", "utf8");
if (!doc.includes("**S103**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p16-s103: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("side_panel_dialog_role_stub")) {
  console.error("verify-shell-chrome-p16-s103: side_panel_dialog_role_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("syncChromeSidePanelDialogRole") ||
  !chrome.includes('role", "dialog"')
) {
  console.error("verify-shell-chrome-p16-s103: dialog role sync missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P16 S103") || !spec.includes('role", "dialog"')) {
  console.error("verify-shell-chrome-p16-s103: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s103_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p16-s103: ok");
