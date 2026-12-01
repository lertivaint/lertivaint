#!/usr/bin/env node
/** CPF-4R-3 — oturum geri yükleme güvenilirliği + kirli kapanış banner. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";
import { verifyExplorerShellFixWaveInLib } from "./lib/explorer-shell-fix-wave.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
verifyExplorerShellFixWaveInLib(lib, errors);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const indexHtml = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/index.html"),
  "utf8",
);
const cpf4r3Rs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf4r3_session.rs"),
  "utf8",
);
const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
const stylesCss = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/styles.css"),
  "utf8",
);

if (!lib.includes('SHELL_CPF4R3_SESSION_CONTRACT: &str = "cpf4r3-session-v1"')) {
  errors.push("lib.rs: SHELL_CPF4R3_SESSION_CONTRACT missing");
}
for (const needle of [
  "shell_session_restore_acknowledge",
  "shell_session_restore_parity_status",
  "shell_session_clean_shutdown",
  "finish_clean_session_exit",
  "acknowledge_session_restore_prompt",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: missing ${needle}`);
  }
}

if (!mainJs.includes('CPF4R3_SESSION_CONTRACT = "cpf4r3-session-v1"')) {
  errors.push("main.js: CPF4R3_SESSION_CONTRACT missing");
}
for (const needle of [
  "shell_session_restore_parity_status",
  "shell_session_clean_shutdown",
  "initSessionRestoreBanner",
  "cpf4r3SessionEventRestore",
  "cpf4r3SessionEventCrash",
  "cpf4r3SessionEventFlush",
  "CPF4R3_SESSION_TELEMETRY_CONTRACT",
]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

for (const needle of [
  "acknowledge_session_restore_prompt",
  "cpf4r3_session_telemetry",
  "session_telemetry_ready",
  "SESSION_RESTORE_EVENT",
  "SESSION_FLUSH_CLEAN_EVENT",
]) {
  if (!cpf4r3Rs.includes(needle)) {
    errors.push(`cpf4r3_session.rs: missing ${needle}`);
  }
}

if (!indexHtml.includes('id="session-restore-banner"')) {
  errors.push("index.html: session-restore-banner missing");
}
if (!shellChrome.includes("finalizeSessionRestorePrompt")) {
  errors.push("shell-chrome.js: finalizeSessionRestorePrompt missing");
}
if (!shellChrome.includes("shell_session_restore_acknowledge")) {
  errors.push("shell-chrome.js: shell_session_restore_acknowledge invoke missing");
}
if (stylesCss.includes(".session-restore-banner.chrome-session-restore-prompt") &&
  /chrome-session-restore-prompt[\s\S]{0,400}position:\s*fixed/.test(stylesCss)) {
  errors.push("styles.css: session restore banner must not use fixed overlay over OSR");
}

if (!cpf4r3Rs.includes("cpf4r3_competitor_contract_ready")) {
  errors.push("cpf4r3_session.rs: cpf4r3_competitor_contract_ready missing");
}

const fixture = path.join(root, "testdata/shell/cpf4r3-session-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/shell/cpf4r3-session-fixture.json missing");
}

const e2e = path.join(root, "e2e/cpf4r3-session-restore.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf4r3-session-restore.spec.mjs missing");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("CPF-4R-3")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-4R-3 row missing");
}

if (errors.length) {
  console.error("verify-cpf4r3-session: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf4r3_", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", {
    stdio: "pipe",
    cwd: root,
  });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4r3-session: Playwright atlandı (Big Sur / SKIP / npx)");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf4r3-session-restore.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf4r3-session: ok");