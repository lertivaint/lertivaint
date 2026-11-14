#!/usr/bin/env node
/**
 * Chrome P9 S79 — sabit Kaydet çubuğu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P9.md", "utf8");
if (!doc.includes("**S79**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p9-s79: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("settings_sticky_save_stub")) {
  console.error("verify-shell-chrome-p9-s79: settings_sticky_save_stub forbidden");
  process.exit(1);
}

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
const bodyStart = html.indexOf('id="shell-settings-body"');
const profileEnd = html.indexOf("</fieldset>", html.indexOf("shell-settings-profile-group"));
const bodyEnd = html.indexOf("</div>", profileEnd);
const actionsInBody = html.indexOf("shell-settings-actions-group", bodyStart);
if (actionsInBody >= bodyStart && actionsInBody < bodyEnd) {
  console.error("verify-shell-chrome-p9-s79: actions must not be inside scroll body");
  process.exit(1);
}
const actionsStart = html.indexOf('id="shell-settings-actions-group"');
if (actionsStart < bodyEnd) {
  console.error("verify-shell-chrome-p9-s79: actions must follow scroll body");
  process.exit(1);
}

const css = readFileSync("apps/explorer-desktop/ui/styles.css", "utf8");
if (!css.includes(".shell-settings-panel > .shell-settings-actions-group")) {
  console.error("verify-shell-chrome-p9-s79: sticky footer styles missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P9 S79") || !spec.includes("sticky save")) {
  console.error("verify-shell-chrome-p9-s79: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s79_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p9-s79: ok");
