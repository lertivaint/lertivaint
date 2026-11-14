#!/usr/bin/env node
/**
 * Chrome P15 S101 — başlangıç üç toggle/panel ARIA turu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P15.md", "utf8");
if (!doc.includes("**S101**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p15-s101: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("startup_aria_tour_stub")) {
  console.error("verify-shell-chrome-p15-s101: startup_aria_tour_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("initChromeSidePanelA11y")) {
  console.error("verify-shell-chrome-p15-s101: init a11y missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (
  !spec.includes("P15 S101") ||
  !spec.includes("#site-permissions-panel") ||
  !spec.includes('aria-expanded", "false"')
) {
  console.error("verify-shell-chrome-p15-s101: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s101_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p15-s101: ok");
