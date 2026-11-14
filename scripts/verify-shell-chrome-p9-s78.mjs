#!/usr/bin/env node
/**
 * Chrome P9 S78 — ayarlar bölüm sırası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P9.md", "utf8");
if (!doc.includes("**S78**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p9-s78: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("settings_section_order_stub")) {
  console.error("verify-shell-chrome-p9-s78: settings_section_order_stub forbidden");
  process.exit(1);
}

const order = [
  "shell-settings-appearance-group",
  "shell-settings-shortcuts-group",
  "shell-settings-downloads-group",
  "shell-settings-profile-group",
  "shell-settings-actions-group",
];
const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
let last = -1;
for (const id of order) {
  const pos = html.indexOf(`id="${id}"`);
  if (pos < 0 || pos <= last) {
    console.error(`verify-shell-chrome-p9-s78: expected order at ${id}`);
    process.exit(1);
  }
  last = pos;
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P9 S78") || !spec.includes("shell-settings-appearance-group ~")) {
  console.error("verify-shell-chrome-p9-s78: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s78_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p9-s78: ok");
