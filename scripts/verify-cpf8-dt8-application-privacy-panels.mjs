#!/usr/bin/env node
/** CPF-8 DT-8 — Application + Privacy dock, hedef seçici, device toolbar. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-dt8-application-privacy-panels-v1";
const errors = [];

const ui = path.join(root, "apps/explorer-desktop/ui");
const checks = [
  [path.join(ui, "shell-devtools-target-picker.js"), [contract]],
  [path.join(ui, "shell-devtools-device-toolbar.js"), ["cpf8Dt8DeviceToolbar"]],
  [
    path.join(ui, "shell-devtools-target-picker.js"),
    ["shell_devtools_page_targets", contract],
  ],
  [path.join(ui, "shell-devtools-dock.js"), ["shell_page_application_frontend", "mountDock(\"application\")", "mountDock(\"privacy\")"]],
  [path.join(ui, "shell-shortcut-dispatch.js"), ["__lertivaTryPageApplicationShortcut", "__lertivaTryPagePrivacyShortcut"]],
  [path.join(ui, "index.html"), ["devtools-dock-application", "devtools-target-picker", "devtools-device-toolbar"]],
  [
    path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
    ["shell_devtools_page_targets", "shell_page_application_frontend", "shell_page_privacy_frontend"],
  ],
  [
    path.join(root, "crates/lertiva-core/src/devtools.rs"),
    ["CPF8_DT8_APPLICATION_PRIVACY_CONTRACT", "| \"application\"", "cpf8_dt8_application_privacy_signoff_ready"],
  ],
  [path.join(root, "docs/CPF8_DEVTOOLS_CHROME_SURPASS_ROADMAP.md"), [contract]],
];

for (const [file, needles] of checks) {
  const text = fs.readFileSync(file, "utf8");
  for (const needle of needles) {
    if (!text.includes(needle)) errors.push(`${path.relative(root, file)}: missing ${needle}`);
  }
}

if (errors.length) {
  console.error("verify-cpf8-dt8-application-privacy-panels: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_dt8_application_privacy", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-dt8-application-privacy-panels: ok (${contract})`);