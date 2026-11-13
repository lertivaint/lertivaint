#!/usr/bin/env node
/**
 * Chrome P10 S83 — Escape ile yan panel kapatma.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P10.md", "utf8");
if (!doc.includes("**S83**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p10-s83: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("side_panel_escape_dismiss_stub")) {
  console.error("verify-shell-chrome-p10-s83: side_panel_escape_dismiss_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("dismissOpenChromeSidePanel") ||
  !chrome.includes("chrome-side-panel:not(.hidden)")
) {
  console.error("verify-shell-chrome-p10-s83: dismiss helper missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P10 S83") || !spec.includes("#history-panel")) {
  console.error("verify-shell-chrome-p10-s83: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s83_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p10-s83: ok");
