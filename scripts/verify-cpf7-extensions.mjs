#!/usr/bin/env node
/** CPF-7 program — saha R0 + competitor MV3 zinciri. */
import { execSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

execSync("node scripts/verify-cpf7-extensions-field-100-plan.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf7-extensions-r0-baseline.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf7-extensions-r1-macos-ui.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf7-extensions-ex2-production-gate.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf7-extensions-ex3-runtime-host-production-gate.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf7-extensions-r2-runtime-host-field.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf7-extensions-ex4-sideload-production-gate.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf7-extensions-r3-sideload-field.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf7-extensions-ex5-golden-green-production-gate.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf7-extensions-r4-golden-green-field.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf7-extensions-mv3.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf7-extensions-r6-program-signoff.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf7-extensions-ex6-field-100-signoff.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-cpf7-extensions: ok");