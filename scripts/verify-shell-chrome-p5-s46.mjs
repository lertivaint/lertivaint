#!/usr/bin/env node
/**
 * Chrome P5 S46 — Ctrl+R yenile kısayolu ayarı.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P5.md", "utf8");
if (!doc.includes("**S46**") || !doc.includes("persist v35")) {
  console.error("verify-shell-chrome-p5-s46: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 35) {
  console.error("verify-shell-chrome-p5-s46: expected persist >= v35");
  process.exit(1);
}
if (lib.includes("refresh_keyboard_shortcut_stub")) {
  console.error("verify-shell-chrome-p5-s46: refresh_keyboard_shortcut_stub forbidden");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("refresh_keyboard_shortcut")) {
  console.error("verify-shell-chrome-p5-s46: missing refresh_keyboard_shortcut");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("refresh_keyboard_shortcut") ||
  !chrome.includes('ev.key.toLowerCase() === "r"')
) {
  console.error("verify-shell-chrome-p5-s46: Ctrl+R gate missing");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("settings-refresh-shortcut")) {
  console.error("verify-shell-chrome-p5-s46: settings UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s46_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p5-s46: ok");
