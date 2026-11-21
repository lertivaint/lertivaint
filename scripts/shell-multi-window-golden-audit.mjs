#!/usr/bin/env node
/** CPF-4 W20 — çoklu pencere derinliği audit (W6/W10 regresyon + cpf4-multi-window-depth-v1). */
import { execSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

const CONTRACT = "cpf4-multi-window-depth-v1";

execSync("cargo test -p lertiva-shell w20_shell_ready_gate --quiet", {
  cwd: root,
  stdio: "inherit",
});

execSync("node scripts/verify-cpf4-shell-chrome-100-wave6.mjs", {
  cwd: root,
  stdio: "inherit",
  env: { ...process.env, PLAYWRIGHT_SKIP: "1" },
});

execSync("node scripts/verify-cpf4-shell-chrome-100-wave10.mjs", {
  cwd: root,
  stdio: "inherit",
  env: { ...process.env, PLAYWRIGHT_SKIP: "1" },
});

console.log(`shell-multi-window-golden-audit: ok (${CONTRACT})`);