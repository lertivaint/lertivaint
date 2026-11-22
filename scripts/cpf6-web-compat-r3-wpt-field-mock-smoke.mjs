#!/usr/bin/env node
/** CPF-6 program R3 — WPT saha kapısı (CI-safe). */
import { execSync } from "node:child_process";
import { fileURLToPath } from "node:url";
import path from "node:path";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf6-web-compat-r3-wpt-field-v1";

execSync("node scripts/verify-cpf6-wpt-subset.mjs", { stdio: "inherit", cwd: root });
execSync("node scripts/mac-explorer-cpf6-wpt-field-probe.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell cpf6_web_compat_r3_ --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log(`cpf6-web-compat-r3-wpt-field-mock-smoke: ok (${contract})`);