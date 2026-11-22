#!/usr/bin/env node
/** CPF-8 program R3 — E11 field mock smoke (CI-safe). */
import { execSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

execSync("node scripts/mac-explorer-cpf8-e11-field-probe.mjs", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell cpf8_devtools_r3_ --quiet", {
  stdio: "inherit",
  cwd: root,
});
console.log("cpf8-devtools-r3-e11-field-mock-smoke: ok (cpf8-devtools-r3-e11-field-v1)");