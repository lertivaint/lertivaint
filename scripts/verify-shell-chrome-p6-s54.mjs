#!/usr/bin/env node
/**
 * Chrome P6 S54 — chord turu ve kısayol kapısı.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P6.md", "utf8");
if (!doc.includes("**S54**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p6-s54: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("keyboard_tour_s54_stub")) {
  console.error("verify-shell-chrome-p6-s54: keyboard_tour_s54_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
for (const needle of [
  "S52–S54",
  "Control+Shift+t",
  "shell_reopen_closed_tab",
  "P6 S54 shortcut setting gates",
  "close_tab_keyboard_shortcut is off",
]) {
  if (!spec.includes(needle)) {
    console.error(`verify-shell-chrome-p6-s54: spec missing ${needle}`);
    process.exit(1);
  }
}

execSync("cargo test -p lertiva-shell s54_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p6-s54: ok");
