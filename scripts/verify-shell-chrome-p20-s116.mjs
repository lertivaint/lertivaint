#!/usr/bin/env node
/**
 * Chrome P20 S116 — ayarlar Shift+Tab tuzağı turu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P20.md", "utf8");
if (!doc.includes("**S116**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p20-s116: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("tab_trap_tour_stub")) {
  console.error("verify-shell-chrome-p20-s116: tab_trap_tour_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P20 S116") || !spec.includes("Shift+Tab")) {
  console.error("verify-shell-chrome-p20-s116: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s116_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p20-s116: ok");
