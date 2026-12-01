#!/usr/bin/env node
/**
 * Kabuk Chrome program repo kapanışı — Playwright / W14–W22 dalgası yok.
 * Tam zincir: verify-shell-chrome-program-complete.mjs
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "shell-chrome-program-repo-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes("SHELL_CHROME_PROGRAM_REPO_CONTRACT") || !lib.includes(contract)) {
  errors.push("lib.rs: SHELL_CHROME_PROGRAM_REPO_CONTRACT");
}

const full = path.join(root, "scripts/verify-shell-chrome-program-complete.mjs");
if (!fs.existsSync(full)) {
  errors.push("verify-shell-chrome-program-complete.mjs missing");
} else {
  const body = fs.readFileSync(full, "utf8");
  if (!body.includes("verify-shell-chrome-program-repo.mjs")) {
    errors.push("verify-shell-chrome-program-complete.mjs: repo variant doc hook");
  }
}

const cpf4 = fs.readFileSync(path.join(root, "docs/CPF4_SHELL_CHROME_100.md"), "utf8");
if (!cpf4.includes("verify-shell-chrome-program-repo.mjs")) {
  errors.push("CPF4_SHELL_CHROME_100.md: repo program closure");
}

if (errors.length) {
  console.error("verify-shell-chrome-program-repo: FAIL (static)");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p50-merge.mjs", { cwd: root, stdio: "inherit" });
execSync("node scripts/verify-cpf2-cpf3-tab-sync-bridge.mjs", { cwd: root, stdio: "inherit" });
execSync("node scripts/verify-c2-shell-competitor.mjs", { cwd: root, stdio: "inherit" });
execSync("cargo test -p lertiva-shell cpfshellchromeprogramcomplete_ -- --nocapture", {
  cwd: root,
  stdio: "inherit",
});

console.log(`verify-shell-chrome-program-repo: ok (${contract})`);