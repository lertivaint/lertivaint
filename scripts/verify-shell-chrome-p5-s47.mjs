#!/usr/bin/env node
/**
 * Chrome P5 S47 — Ctrl+W sekme kapat kısayolu ayarı.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P5.md", "utf8");
if (!doc.includes("**S47**") || !doc.includes("persist v36")) {
  console.error("verify-shell-chrome-p5-s47: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 36) {
  console.error("verify-shell-chrome-p5-s47: expected persist >= v36");
  process.exit(1);
}
if (lib.includes("close_tab_keyboard_shortcut_stub")) {
  console.error("verify-shell-chrome-p5-s47: close_tab_keyboard_shortcut_stub forbidden");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("close_tab_keyboard_shortcut")) {
  console.error("verify-shell-chrome-p5-s47: missing close_tab_keyboard_shortcut");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("close_tab_keyboard_shortcut") ||
  !chrome.includes('ev.key.toLowerCase() === "w"')
) {
  console.error("verify-shell-chrome-p5-s47: Ctrl+W gate missing");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("settings-close-tab-shortcut")) {
  console.error("verify-shell-chrome-p5-s47: settings UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s47_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p5-s47: ok");
