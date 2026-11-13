#!/usr/bin/env node
/**
 * Chrome P14 S98 — site izinleri + ayarlar a11y turu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P14.md", "utf8");
if (!doc.includes("**S98**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p14-s98: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("a11y_sync_tour_extend_stub")) {
  console.error("verify-shell-chrome-p14-s98: a11y_sync_tour_extend_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("syncChromeSidePanelA11y")) {
  console.error("verify-shell-chrome-p14-s98: a11y sync missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P14 S98") || !spec.includes("settings dismiss a11y")) {
  console.error("verify-shell-chrome-p14-s98: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s98_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p14-s98: ok");
