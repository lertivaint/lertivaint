#!/usr/bin/env node
/**
 * Chrome P13 S94 — yan panel aria-hidden senkronu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P13.md", "utf8");
if (!doc.includes("**S94**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p13-s94: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("side_panel_aria_hidden_stub")) {
  console.error("verify-shell-chrome-p13-s94: side_panel_aria_hidden_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("syncChromeSidePanelAriaHidden")) {
  console.error("verify-shell-chrome-p13-s94: aria-hidden sync missing");
  process.exit(1);
}

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!html.includes('id="shell-settings-panel"') || !html.includes("aria-hidden=\"true\"")) {
  console.error("verify-shell-chrome-p13-s94: panel aria-hidden attrs missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P13 S94") || !spec.includes('aria-hidden", "false"')) {
  console.error("verify-shell-chrome-p13-s94: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s94_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p13-s94: ok");
