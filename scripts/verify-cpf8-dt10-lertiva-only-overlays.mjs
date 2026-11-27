#!/usr/bin/env node
/** DT-10 — Lertiva-only DevTools timeline overlay. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-dt10-lertiva-only-overlays-v1";
const errors = [];

const checks = [
  [path.join(root, "apps/explorer-desktop/ui/shell-devtools-lertiva-timeline.js"), [contract]],
  [path.join(root, "apps/explorer-desktop/ui/shell-devtools-dock.js"), ["initDevToolsLertivaTimeline"]],
  [path.join(root, "apps/explorer-desktop/ui/index.html"), ["devtools-lertiva-timeline", "devtools-lertiva-timeline-toggle"]],
  [
    path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
    ["fn shell_devtools_lertiva_timeline_snapshot"],
  ],
  [
    path.join(root, "crates/lertiva-core/src/devtools.rs"),
    ["CPF8_DT10_LERTIVA_ONLY_OVERLAYS_CONTRACT", "devtools_lertiva_timeline_snapshot"],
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
  console.error("verify-cpf8-dt10-lertiva-only-overlays: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_dt10_lertiva", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-dt10-lertiva-only-overlays: ok (${contract})`);