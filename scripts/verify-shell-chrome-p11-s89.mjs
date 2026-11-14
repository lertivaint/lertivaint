#!/usr/bin/env node
/**
 * Chrome P11 S89 — site izinleri + ayarlar odak turu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P11.md", "utf8");
if (!doc.includes("**S89**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p11-s89: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("side_panel_focus_tour_extend_stub")) {
  console.error("verify-shell-chrome-p11-s89: side_panel_focus_tour_extend_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("site-permissions-panel") ||
  !chrome.includes("shell-settings-toggle")
) {
  console.error("verify-shell-chrome-p11-s89: panel toggle map incomplete");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (
  !spec.includes("P11 S89") ||
  !spec.includes("#site-permissions-toggle") ||
  !spec.includes("#shell-settings-panel-close")
) {
  console.error("verify-shell-chrome-p11-s89: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s89_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p11-s89: ok");
