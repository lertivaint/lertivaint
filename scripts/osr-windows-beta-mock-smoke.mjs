#!/usr/bin/env node
/** CPF-2R-7 — Windows OSR R3w beta (repo / CI). */
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const fixture = JSON.parse(
  readFileSync(join(root, "testdata/osr/cpf2-osr-windows-beta-fixture.json"), "utf8"),
);
if (fixture.contract !== "cpf2-osr-windows-beta-v1") {
  console.error("osr-windows-beta-mock-smoke: FAIL contract");
  process.exit(1);
}

const matrix = readFileSync(join(root, "docs/OSR_HARDWARE_MATRIX.md"), "utf8");
if (!matrix.includes(fixture.hardware_matrix_row)) {
  console.error("osr-windows-beta-mock-smoke: FAIL OSR_HARDWARE_MATRIX");
  process.exit(1);
}

const winRust = readFileSync(join(root, "crates/lertiva-core/src/osr_windows.rs"), "utf8");
if (!winRust.includes("evaluate_windows_osr_r3w_gate")) {
  console.error("osr-windows-beta-mock-smoke: FAIL osr_windows gate");
  process.exit(1);
}

execFileSync("bash", [join(root, "scripts/run-osr-windows-beta-smoke.sh")], {
  stdio: "inherit",
  cwd: root,
});

console.log(`osr-windows-beta-mock-smoke: contract=${fixture.contract}`);
console.log(`matrix_row=${fixture.hardware_matrix_row}`);
console.log("osr-windows-beta-mock-smoke: ok");