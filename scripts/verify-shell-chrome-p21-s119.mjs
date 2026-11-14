#!/usr/bin/env node
/**
 * Chrome P21 S119 — site permissions Shift+Tab trap tour.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P21.md", "utf8");
if (!doc.includes("**S119**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p21-s119: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("site_perms_shift_trap_stub")) {
  console.error("verify-shell-chrome-p21-s119: site_perms_shift_trap_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P21 S119") || !spec.includes("Shift+Tab")) {
  console.error("verify-shell-chrome-p21-s119: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s119_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p21-s119: ok");
