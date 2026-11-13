#!/usr/bin/env node
/**
 * Chrome P21 S118 — modal tab trap + site permissions tour.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P21.md", "utf8");
if (!doc.includes("**S118**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p21-s118: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("tab_trap_site_perms_stub")) {
  console.error("verify-shell-chrome-p21-s118: tab_trap_site_perms_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
const trapBody = chrome.split("handleChromeSidePanelTabTrap")[1] ?? "";
if (!trapBody.includes('getAttribute("role")') || !trapBody.includes("aria-modal")) {
  console.error("verify-shell-chrome-p21-s118: modal guard missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P21 S118") || !spec.includes("site-permissions-rows")) {
  console.error("verify-shell-chrome-p21-s118: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s118_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p21-s118: ok");
