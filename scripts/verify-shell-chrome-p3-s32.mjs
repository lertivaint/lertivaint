#!/usr/bin/env node
/**
 * Chrome P3 S32 — Ctrl+H geçmiş paneli kısayolu (ayar ile kapatılabilir).
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P3.md", "utf8");
if (!doc.includes("**S32**") || !doc.includes("persist v23")) {
  console.error("verify-shell-chrome-p3-s32: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 23) {
  console.error("verify-shell-chrome-p3-s32: expected persist >= v23");
  process.exit(1);
}
if (lib.includes("history_keyboard_shortcut_stub")) {
  console.error("verify-shell-chrome-p3-s32: history_keyboard_shortcut_stub forbidden");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("history_keyboard_shortcut")) {
  console.error("verify-shell-chrome-p3-s32: missing history_keyboard_shortcut");
  process.exit(1);
}

const main = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (
  !main.includes("chromeHistoryKeyboardShortcutEnabled") ||
  !main.includes('ev.key.toLowerCase() === "h"')
) {
  console.error("verify-shell-chrome-p3-s32: Ctrl+H wiring missing");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("settings-history-keyboard-shortcut")) {
  console.error("verify-shell-chrome-p3-s32: settings UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s32_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p3-s32: ok");
