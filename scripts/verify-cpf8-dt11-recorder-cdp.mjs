#!/usr/bin/env node
/** CPF-8 DT-11 — Recorder dock + CDP replay fixture. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-dt11-recorder-cdp-v1";
const errors = [];

const ui = path.join(root, "apps/explorer-desktop/ui");
const fixture = path.join(root, "testdata/devtools/cpf8-recorder-replay-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/devtools/cpf8-recorder-replay-fixture.json missing");
} else {
  const fx = fs.readFileSync(fixture, "utf8");
  if (!fx.includes(contract) || !fx.includes("replay_steps")) {
    errors.push("recorder replay fixture incomplete");
  }
}

const checks = [
  [path.join(ui, "shell-devtools-dock.js"), ["shell_page_recorder_frontend", 'mountDock("recorder")']],
  [path.join(ui, "shell-shortcut-dispatch.js"), ["__lertivaTryPageRecorderShortcut"]],
  [path.join(ui, "index.html"), ["devtools-dock-recorder"]],
  [
    path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
    ["shell_page_recorder_frontend"],
  ],
  [
    path.join(root, "crates/lertiva-core/src/devtools.rs"),
    ["CPF8_DT11_RECORDER_CDP_CONTRACT", "| \"recorder\"", "cpf8_dt11_recorder_cdp_signoff_ready"],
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
  console.error("verify-cpf8-dt11-recorder-cdp: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_dt11_recorder", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-dt11-recorder-cdp: ok (${contract})`);