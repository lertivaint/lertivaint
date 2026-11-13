#!/usr/bin/env node
/**
 * Chrome P7 S68 — Ctrl+Shift+T/P/G sekme akorları kapısı.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P7.md", "utf8");
if (!doc.includes("**S68**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p7-s68: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
if (!versionMatch || Number(versionMatch[1]) !== 39) {
  console.error("verify-shell-chrome-p7-s68: expected persist v39");
  process.exit(1);
}
if (lib.includes("keyboard_tour_p7_s68_stub")) {
  console.error("verify-shell-chrome-p7-s68: keyboard_tour_p7_s68_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
for (const needle of [
  "P7 S68",
  "Control+Shift+t",
  "shell_reopen_closed_tab",
  "shell_toggle_pin_tab",
  "shell_ungroup_active_tab",
  "tab_shift_chord_keyboard_shortcut is off",
]) {
  if (!spec.includes(needle)) {
    console.error(`verify-shell-chrome-p7-s68: spec missing ${needle}`);
    process.exit(1);
  }
}

execSync("cargo test -p lertiva-shell s68_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p7-s68: ok");
