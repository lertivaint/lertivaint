#!/usr/bin/env node
/**
 * Chrome P10 S85 — Ctrl+Enter ayarları kaydet.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P10.md", "utf8");
if (!doc.includes("**S85**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p10-s85: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("settings_ctrl_enter_save_stub")) {
  console.error("verify-shell-chrome-p10-s85: settings_ctrl_enter_save_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes('ev.key !== "Enter"') ||
  !chrome.includes("__lertivaShellSaveSettings") ||
  !chrome.includes("shell-settings-panel")
) {
  console.error("verify-shell-chrome-p10-s85: ctrl+enter save handler missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P10 S85") || !spec.includes("shell_update_settings")) {
  console.error("verify-shell-chrome-p10-s85: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s85_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p10-s85: ok");
