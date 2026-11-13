#!/usr/bin/env node
/**
 * Chrome P10 S82 — Escape ile ayarları kapat.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P10.md", "utf8");
if (!doc.includes("**S82**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p10-s82: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
if (!versionMatch || Number(versionMatch[1]) !== 39) {
  console.error("verify-shell-chrome-p10-s82: expected persist v39");
  process.exit(1);
}
if (lib.includes("settings_escape_dismiss_stub")) {
  console.error("verify-shell-chrome-p10-s82: settings_escape_dismiss_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes('ev.key !== "Escape"') ||
  !chrome.includes("shell-settings-panel") ||
  !chrome.includes('toggleSidePanel("shell-settings-panel", false)')
) {
  console.error("verify-shell-chrome-p10-s82: escape dismiss handler missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P10 S82") || !spec.includes('keyboard.press("Escape")')) {
  console.error("verify-shell-chrome-p10-s82: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s82_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p10-s82: ok");
