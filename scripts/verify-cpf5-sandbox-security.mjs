#!/usr/bin/env node
/** CPF-5 — sandbox ürün kapıları (Linux matrix + macOS CEF helper + izinler). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);

const wave = "0.0.128-cpfshellb2programkapanis-program-signoff";
if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: EXPLORER_SHELL_FIX_WAVE must be ${wave}`);
}

if (!lib.includes('SHELL_SANDBOX_CPF5_CONTRACT: &str = "cpf5-sandbox-v1"')) {
  errors.push("lib.rs: SHELL_SANDBOX_CPF5_CONTRACT missing");
}
if (!lib.includes("shell_sandbox_parity_status")) {
  errors.push("lib.rs: shell_sandbox_parity_status command missing");
}
if (!lib.includes("CPF-5")) {
  errors.push("lib.rs: sandbox_roadmap_phase must reference CPF-5");
}

if (!mainJs.includes('CPF5_SANDBOX_SECURITY_CONTRACT = "cpf5-sandbox-v1"')) {
  errors.push("main.js: CPF5_SANDBOX_SECURITY_CONTRACT missing");
}
if (!mainJs.includes("shell_sandbox_parity_status")) {
  errors.push("main.js: bootstrap shell_sandbox_parity_status call missing");
}

if (!shellChrome.includes("shell_sandbox_parity_status")) {
  errors.push("shell-chrome.js: settings panel sandbox parity missing");
}

for (const doc of [
  "docs/threat-models/v2-desktop-production.md",
  "docs/threat-models/v3-lertiva-protocol.md",
  "docs/SANDBOX_PLATFORM_ROADMAP.md",
]) {
  if (!fs.existsSync(path.join(root, doc))) {
    errors.push(`missing ${doc}`);
  }
}

const roadmap = fs.readFileSync(
  path.join(root, "docs/SANDBOX_PLATFORM_ROADMAP.md"),
  "utf8",
);
if (!roadmap.includes("CPF-5")) {
  errors.push("SANDBOX_PLATFORM_ROADMAP.md: CPF-5 reference missing");
}

if (errors.length) {
  console.error("verify-cpf5-sandbox-security: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-b4-sandbox-linux-parity.mjs", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-cpf5-sandbox-field-100-plan.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf5-sandbox-r0-baseline.mjs", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-cpf5-sandbox-sf2-macos-production.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf5-sandbox-sf3-linux-seccomp.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf5-sandbox-sf4-windows-job.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf5-sandbox-sf5-cef-helper-release.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf5-sandbox-sf6-field-100-signoff.mjs", {
  stdio: "inherit",
  cwd: root,
});
const fieldVerifies = [
  "verify-cpf5-sandbox-r1-macos-ui.mjs",
  "verify-cpf5-sandbox-r2-cef-helper-field.mjs",
  "verify-cpf5-sandbox-r3-site-isolation-field.mjs",
  "verify-cpf5-sandbox-r4-security-panel-field.mjs",
  "verify-cpf5-sandbox-r5-seatbelt-field.mjs",
];
for (const script of fieldVerifies) {
  execSync(`node scripts/${script}`, { stdio: "inherit", cwd: root });
}
execSync("node scripts/verify-cpf5-sandbox-r6-program-signoff.mjs", {
  stdio: "inherit",
  cwd: root,
});
console.log("verify-cpf5-sandbox-security: ok");