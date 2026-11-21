#!/usr/bin/env node
/** CPF-4 W21 — indirme/bookmark derinliği audit (W7 + CPF-4.3/4.4 regresyon). */
import { execSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

const CONTRACT = "cpf4-downloads-bookmarks-depth-v1";

execSync("cargo test -p lertiva-shell w21_shell_ready_gate --quiet", {
  cwd: root,
  stdio: "inherit",
});

execSync("node scripts/verify-cpf4-shell-chrome-100-wave7.mjs", {
  cwd: root,
  stdio: "inherit",
  env: { ...process.env, PLAYWRIGHT_SKIP: "1" },
});

execSync("node scripts/verify-cpf4-download-shelf.mjs", {
  cwd: root,
  stdio: "inherit",
  env: { ...process.env, PLAYWRIGHT_SKIP: "1" },
});

execSync("node scripts/verify-cpf4-bookmark-folder-dnd.mjs", {
  cwd: root,
  stdio: "inherit",
  env: { ...process.env, PLAYWRIGHT_SKIP: "1" },
});

console.log(`shell-downloads-bookmarks-field-audit: ok (${CONTRACT})`);