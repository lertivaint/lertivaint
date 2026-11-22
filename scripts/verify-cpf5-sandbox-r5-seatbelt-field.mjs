#!/usr/bin/env node
/** CPF-5 program R5 — kademeli seatbelt saha. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const required = [
  "scripts/mac-explorer-cpf5-seatbelt-field-smoke.sh",
  "scripts/cpf5-sandbox-r5-seatbelt-mock-smoke.mjs",
  "crates/lertiva-shell/src/cpf5_sandbox_r5_seatbelt.rs",
  "testdata/shell/cpf5-sandbox-r5-seatbelt-fixture.json",
  "docs/macos-renderer-seatbelt.sb",
  "docs/CPF5_SANDBOX_100.md",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!shellChrome.includes("cpf5SandboxSeatbeltOptInLine")) {
  errors.push("shell-chrome.js: cpf5SandboxSeatbeltOptInLine missing");
}

for (const ftl of ["en.ftl", "tr.ftl"]) {
  const text = fs.readFileSync(
    path.join(root, "apps/explorer-desktop/ui/locales", ftl),
    "utf8",
  );
  if (!text.includes("shell-settings-sandbox-seatbelt-optin-hint")) {
    errors.push(`${ftl}: seatbelt opt-in hint missing`);
  }
}

const roadmap = fs.readFileSync(
  path.join(root, "docs/SANDBOX_PLATFORM_ROADMAP.md"),
  "utf8",
);
if (!roadmap.includes("LERTIVAINT_MACOS_SEATBELT_RENDERER")) {
  errors.push("SANDBOX_PLATFORM_ROADMAP.md: seatbelt opt-in env missing");
}

if (errors.length) {
  console.error("verify-cpf5-sandbox-r5-seatbelt-field: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/cpf5-sandbox-r5-seatbelt-mock-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf5_sandbox_r5_", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-cpf5-sandbox-r5-seatbelt-field: ok");