#!/usr/bin/env node
/**
 * Chrome P2 S26 — Alt+Home ana sayfa kısayolu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P2.md", "utf8");
if (!doc.includes("**S26**") || !doc.includes("persist v18")) {
  console.error("verify-shell-chrome-p2-s26: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion < 18) {
  console.error("verify-shell-chrome-p2-s26: expected persist >= v18");
  process.exit(1);
}
if (lib.includes("home_shortcut_stub")) {
  console.error("verify-shell-chrome-p2-s26: home_shortcut_stub forbidden");
  process.exit(1);
}

const settings = readFileSync("crates/lertiva-shell/src/shell_settings.rs", "utf8");
if (!settings.includes("home_keyboard_shortcut")) {
  console.error("verify-shell-chrome-p2-s26: missing home_keyboard_shortcut");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes('ev.key === "Home"') || !chrome.includes("home_keyboard_shortcut")) {
  console.error("verify-shell-chrome-p2-s26: Alt+Home handler missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("Alt+Home") || !spec.includes("shell_navigate_home")) {
  console.error("verify-shell-chrome-p2-s26: keyboard tour missing Alt+Home");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s26_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p2-s26: ok");
