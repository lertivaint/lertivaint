#!/usr/bin/env node
/**
 * Chrome P9 S77 — kaydırılabilir ayarlar gövdesi.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P9.md", "utf8");
if (!doc.includes("**S77**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p9-s77: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const versionMatch = lib.match(/PERSIST_VERSION:\s*u32\s*=\s*(\d+)/);
if (!versionMatch || Number(versionMatch[1]) !== 39) {
  console.error("verify-shell-chrome-p9-s77: expected persist v39");
  process.exit(1);
}
if (lib.includes("settings_scroll_body_stub")) {
  console.error("verify-shell-chrome-p9-s77: settings_scroll_body_stub forbidden");
  process.exit(1);
}

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
const bodyStart = html.indexOf('id="shell-settings-body"');
if (bodyStart < 0 || !html.includes("shell-settings-panel")) {
  console.error("verify-shell-chrome-p9-s77: missing settings body or panel class");
  process.exit(1);
}
const profileEnd = html.indexOf("</fieldset>", html.indexOf("shell-settings-profile-group"));
const bodyEnd = html.indexOf("</div>", profileEnd);
const actionsStart = html.indexOf('id="shell-settings-actions-group"');
if (actionsStart <= bodyEnd) {
  console.error("verify-shell-chrome-p9-s77: actions must be outside scroll body (S79+)");
  process.exit(1);
}
for (const id of [
  "shell-settings-profile-group",
  "shell-settings-appearance-group",
  "shell-settings-shortcuts-group",
  "shell-settings-downloads-group",
]) {
  const pos = html.indexOf(`id="${id}"`);
  if (pos < bodyStart || pos > bodyEnd) {
    console.error(`verify-shell-chrome-p9-s77: ${id} must be inside settings body`);
    process.exit(1);
  }
}

const css = readFileSync("apps/explorer-desktop/ui/styles.css", "utf8");
if (!css.includes(".shell-settings-body") || !css.includes("overflow-y: auto")) {
  console.error("verify-shell-chrome-p9-s77: scroll styles missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P9 S77") || !spec.includes("shell-settings-body")) {
  console.error("verify-shell-chrome-p9-s77: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s77_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p9-s77: ok");
