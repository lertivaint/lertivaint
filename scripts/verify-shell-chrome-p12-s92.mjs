#!/usr/bin/env node
/**
 * Chrome P12 S92 — site izinleri + ayarlar aria-expanded turu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P12.md", "utf8");
if (!doc.includes("**S92**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p12-s92: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("side_panel_aria_tour_extend_stub")) {
  console.error("verify-shell-chrome-p12-s92: side_panel_aria_tour_extend_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("syncChromeSidePanelToggleExpanded")) {
  console.error("verify-shell-chrome-p12-s92: aria sync missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (
  !spec.includes("P12 S92") ||
  !spec.includes("#shell-settings-toggle") ||
  !spec.includes('aria-expanded", "false"')
) {
  console.error("verify-shell-chrome-p12-s92: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s92_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p12-s92: ok");
