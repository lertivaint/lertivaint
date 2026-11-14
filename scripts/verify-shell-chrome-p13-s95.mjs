#!/usr/bin/env node
/**
 * Chrome P13 S95 — ayarlar aria-hidden turu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P13.md", "utf8");
if (!doc.includes("**S95**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p13-s95: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("settings_aria_hidden_tour_stub")) {
  console.error("verify-shell-chrome-p13-s95: settings_aria_hidden_tour_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("syncChromeSidePanelAriaHidden")) {
  console.error("verify-shell-chrome-p13-s95: aria-hidden sync missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P13 S95") || !spec.includes("#shell-settings-panel")) {
  console.error("verify-shell-chrome-p13-s95: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s95_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p13-s95: ok");
