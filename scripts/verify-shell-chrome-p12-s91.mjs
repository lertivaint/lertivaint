#!/usr/bin/env node
/**
 * Chrome P12 S91 — yan panel toggle aria-expanded.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P12.md", "utf8");
if (!doc.includes("**S91**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p12-s91: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("side_panel_aria_expanded_stub")) {
  console.error("verify-shell-chrome-p12-s91: side_panel_aria_expanded_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("syncChromeSidePanelToggleExpanded")) {
  console.error("verify-shell-chrome-p12-s91: aria sync missing");
  process.exit(1);
}

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (
  !html.includes('id="site-permissions-toggle"') ||
  !html.includes('aria-controls="shell-settings-panel"')
) {
  console.error("verify-shell-chrome-p12-s91: toggle aria-controls incomplete");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P12 S91") || !spec.includes('aria-expanded", "true"')) {
  console.error("verify-shell-chrome-p12-s91: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s91_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p12-s91: ok");
