#!/usr/bin/env node
/**
 * Chrome P5 S48 — Ctrl+←/→ geçmiş gezinme kısayolu ayarı.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P5.md", "utf8");
if (!doc.includes("**S48**") || !doc.includes("persist v37")) {
  console.error("verify-shell-chrome-p5-s48: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 37) {
  console.error("verify-shell-chrome-p5-s48: expected persist >= v37");
  process.exit(1);
}
if (lib.includes("history_navigation_keyboard_shortcut_stub")) {
  console.error("verify-shell-chrome-p5-s48: history_navigation_keyboard_shortcut_stub forbidden");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("history_navigation_keyboard_shortcut")) {
  console.error("verify-shell-chrome-p5-s48: missing history_navigation_keyboard_shortcut");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (
  !chrome.includes("history_navigation_keyboard_shortcut") ||
  !chrome.includes('ev.key === "ArrowLeft"') ||
  !chrome.includes('ev.key === "ArrowRight"')
) {
  console.error("verify-shell-chrome-p5-s48: Ctrl+arrow gate missing");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("settings-history-navigation-shortcut")) {
  console.error("verify-shell-chrome-p5-s48: settings UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s48_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p5-s48: ok");
