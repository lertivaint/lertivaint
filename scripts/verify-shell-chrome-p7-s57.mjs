#!/usr/bin/env node
/**
 * Chrome P7 S57 — yakınlaştırma klavye turu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P7.md", "utf8");
if (!doc.includes("**S57**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p7-s57: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (persistVersion(lib) !== 39) {
  console.error("verify-shell-chrome-p7-s57: expected persist v39");
  process.exit(1);
}
if (lib.includes("keyboard_tour_p7_s57_stub")) {
  console.error("verify-shell-chrome-p7-s57: keyboard_tour_p7_s57_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
for (const needle of [
  "P7 S57",
  "Control+=",
  "Control+-",
  "Control+0",
  "shell_zoom_adjust",
  "shell_zoom_reset",
  "zoom_keyboard_shortcut is off",
]) {
  if (!spec.includes(needle)) {
    console.error(`verify-shell-chrome-p7-s57: spec missing ${needle}`);
    process.exit(1);
  }
}

execSync("cargo test -p lertiva-shell s57_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p7-s57: ok");

function persistVersion(source) {
  const match = source.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
  return match ? Number(match[1]) : 0;
}
