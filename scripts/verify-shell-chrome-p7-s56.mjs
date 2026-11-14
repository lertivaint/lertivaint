#!/usr/bin/env node
/**
 * Chrome P7 S56 — site izinleri klavye turu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P7.md", "utf8");
if (!doc.includes("**S56**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p7-s56: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
const persistVersion = versionMatch ? Number(versionMatch[1]) : 0;
if (persistVersion !== 39) {
  console.error("verify-shell-chrome-p7-s56: expected persist v39");
  process.exit(1);
}
if (lib.includes("keyboard_tour_p7_stub")) {
  console.error("verify-shell-chrome-p7-s56: keyboard_tour_p7_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
for (const needle of [
  "P7 S56",
  "Control+Shift+e",
  "site-permissions-panel",
  "shell_site_permissions_panel",
  "site_permissions_keyboard_shortcut is off",
]) {
  if (!spec.includes(needle)) {
    console.error(`verify-shell-chrome-p7-s56: spec missing ${needle}`);
    process.exit(1);
  }
}

execSync("cargo test -p lertiva-shell s56_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p7-s56: ok");
