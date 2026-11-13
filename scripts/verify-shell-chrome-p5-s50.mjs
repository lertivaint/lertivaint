#!/usr/bin/env node
/**
 * Chrome P5 S50 — Ctrl+Shift+T/P/G sekme kısayolu ayarı.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P5.md", "utf8");
if (!doc.includes("**S50**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p5-s50: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 39) {
  console.error("verify-shell-chrome-p5-s50: expected persist >= v39");
  process.exit(1);
}
if (lib.includes("tab_shift_chord_keyboard_shortcut_stub")) {
  console.error("verify-shell-chrome-p5-s50: tab_shift_chord_keyboard_shortcut_stub forbidden");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("tab_shift_chord_keyboard_shortcut")) {
  console.error("verify-shell-chrome-p5-s50: missing tab_shift_chord_keyboard_shortcut");
  process.exit(1);
}

const main = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (
  !main.includes("chromeTabShiftChordKeyboardShortcutEnabled") ||
  !main.includes('shift && ev.key.toLowerCase() === "t"') ||
  !main.includes('shift && ev.key.toLowerCase() === "p"') ||
  !main.includes('shift && ev.key.toLowerCase() === "g"')
) {
  console.error("verify-shell-chrome-p5-s50: Ctrl+Shift+T/P/G gate missing");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!ui.includes("settings-tab-shift-chord-shortcut")) {
  console.error("verify-shell-chrome-p5-s50: settings UI missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s50_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p5-s50: ok");
