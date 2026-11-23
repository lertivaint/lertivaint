#!/usr/bin/env node
/** CPF-8 ED-4 — F12 / ⌥⌘I page Elements shortcuts + 100% rubric. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-ed4-elements-shortcut-v1";
const errors = [];

for (const [file, needles] of [
  [
    path.join(root, "crates/lertiva-core/src/devtools.rs"),
    [
      "CPF8_ELEMENTS_IN_APP_ED4_SHORTCUT_PERCENT",
      "cpf8_page_inspector_shortcut_ready",
      "cpf8_elements_dom_signoff_ready",
      "CPF8_ELEMENTS_DOM_SHORTCUT_CONTRACT",
    ],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/shell-page-devtools-shortcuts.js"),
    ["F12", "__lertivaTryPageDevToolsShortcut", contract],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/shell-fluidity-diag-boot.js"),
    ["__lertivaTryPageDevToolsShortcut"],
  ],
  [path.join(root, "apps/explorer-desktop/ui/main.js"), ["initPageDevToolsShortcuts"]],
  [path.join(root, "apps/explorer-desktop/ui/index.html"), ["devtools-page-shortcut-hint"]],
  [path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"), ["elements_dom_signoff_ready"]],
]) {
  const text = fs.readFileSync(file, "utf8");
  for (const needle of needles) {
    if (!text.includes(needle)) {
      errors.push(`${path.basename(file)}: missing ${needle}`);
    }
  }
}

const plan = path.join(root, "docs/CPF8_ELEMENTS_DOM_100_PLAN.md");
if (fs.existsSync(plan) && !fs.readFileSync(plan, "utf8").includes("ED-4")) {
  errors.push("CPF8_ELEMENTS_DOM plan: ED-4 section missing");
}

if (errors.length) {
  console.error("verify-cpf8-ed4-elements-shortcut: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_elements_ed0", {
  stdio: "inherit",
  cwd: root,
});

execSync("node scripts/verify-cpf8-cn0-console-rubric.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-ed4-elements-shortcut: ok (${contract})`);