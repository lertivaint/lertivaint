#!/usr/bin/env node
/** CPF-4 W19 — profil/ayar derinliği audit (W5/W9 regresyon + cpf4-settings-depth-v1). */
import { execSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

const CONTRACT = "cpf4-settings-depth-v1";

execSync("cargo test -p lertiva-shell w19_shell_ready_gate --quiet", {
  cwd: root,
  stdio: "inherit",
});

execSync("node scripts/verify-cpf4-shell-chrome-100-wave5.mjs", {
  cwd: root,
  stdio: "inherit",
  env: { ...process.env, PLAYWRIGHT_SKIP: "1" },
});

execSync("node scripts/verify-cpf4-shell-chrome-100-wave9.mjs", {
  cwd: root,
  stdio: "inherit",
  env: { ...process.env, PLAYWRIGHT_SKIP: "1" },
});

console.log(`shell-settings-chrome-depth-audit: ok (${CONTRACT})`);