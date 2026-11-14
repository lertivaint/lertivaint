#!/usr/bin/env node
/**
 * Chrome P16 S104 — üç panel dialog rolü klavye turu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P16.md", "utf8");
if (!doc.includes("**S104**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p16-s104: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("dialog_role_tour_stub")) {
  console.error("verify-shell-chrome-p16-s104: dialog_role_tour_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (
  !spec.includes("P16 S104") ||
  !spec.includes('#shell-settings-panel")).toHaveAttribute("role", "dialog")') ||
  !spec.includes('#site-permissions-panel")).toHaveAttribute("role", "dialog")')
) {
  console.error("verify-shell-chrome-p16-s104: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s104_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p16-s104: ok");
