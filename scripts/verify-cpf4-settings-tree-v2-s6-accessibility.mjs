#!/usr/bin/env node
/** CPF-4 settings tree S6 — accessibility surfaces. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const stamp = "cpf4-settings-tree-v2-s6-accessibility";
const wave = "0.0.137-cpf4-settings-tree-v2-s6-accessibility-7ba5";
const errors = [];
const html = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/index.html"), "utf8");
const js = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"), "utf8");
const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
const rs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/shell_settings.rs"),
  "utf8",
);
const css = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/product-premium.css"),
  "utf8",
);

if (!html.includes(`data-cpf4-settings-tree-v2-s6="${stamp}"`)) {
  errors.push("index.html: data-cpf4-settings-tree-v2-s6 marker missing");
}
if (!html.includes(wave)) {
  errors.push(`index.html: shell UI ship wave must be ${wave}`);
}
if (html.includes("shell-settings-tree-v2-placeholder-body") && html.includes(stamp)) {
  const acc = html.match(/shell-settings-accessibility-group[\s\S]{0,1600}/);
  if (acc && acc[0].includes("shell-settings-tree-v2-placeholder-body")) {
    errors.push("index.html: accessibility still uses S0 placeholder");
  }
}
for (const id of ["settings-enhanced-focus-rings", "settings-force-reduced-motion"]) {
  if (!html.includes(`id="${id}"`)) {
    errors.push(`index.html: missing #${id}`);
  }
}
if (!js.includes("initChromeSettingsAccessibilityDepth")) {
  errors.push("shell-chrome.js: accessibility init missing");
}
if (!js.includes("syncAccessibilityChromeFromSettings")) {
  errors.push("shell-chrome.js: accessibility sync missing");
}
if (
  !mainJs.includes("enhanced_focus_rings_enabled") ||
  !mainJs.includes("force_reduced_motion")
) {
  errors.push("main.js: accessibility settings not wired to shell_update_settings");
}
if (!rs.includes("sync_accessibility_prefs_process_env")) {
  errors.push("shell_settings.rs: accessibility env sync missing");
}
if (!css.includes("data-cpf4-accessibility-reduced-motion-force")) {
  errors.push("product-premium.css: forced reduced-motion rules missing");
}

if (errors.length) {
  console.error("verify-cpf4-settings-tree-v2-s6-accessibility: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf4-settings-tree-v2-s6-accessibility: ok (${stamp})`);