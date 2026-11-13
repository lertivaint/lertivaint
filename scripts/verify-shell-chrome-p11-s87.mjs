#!/usr/bin/env node
/**
 * Chrome P11 S87 — yan panel açılınca Kapat odak.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P11.md", "utf8");
if (!doc.includes("**S87**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p11-s87: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("side_panel_open_focus_close_stub")) {
  console.error("verify-shell-chrome-p11-s87: side_panel_open_focus_close_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("focusChromeSidePanelClose") ||
  !chrome.includes(".chrome-side-panel-close")
) {
  console.error("verify-shell-chrome-p11-s87: focus-on-open handler missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P11 S87") || !spec.includes("#history-panel-close")) {
  console.error("verify-shell-chrome-p11-s87: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s87_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p11-s87: ok");
