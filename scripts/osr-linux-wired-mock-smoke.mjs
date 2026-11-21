#!/usr/bin/env node
/** CPF-2R-8 — Linux wired e2e (repo / CI). */
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const fixture = JSON.parse(
  readFileSync(join(root, "testdata/osr/cpf2-osr-linux-wired-fixture.json"), "utf8"),
);
if (fixture.contract !== "cpf2-osr-linux-wired-v1") {
  console.error("osr-linux-wired-mock-smoke: FAIL contract");
  process.exit(1);
}

const matrix = readFileSync(join(root, "docs/OSR_HARDWARE_MATRIX.md"), "utf8");
for (const row of fixture.hardware_matrix_rows) {
  if (!matrix.includes(row)) {
    console.error(`osr-linux-wired-mock-smoke: FAIL matrix row ${row}`);
    process.exit(1);
  }
}

execFileSync("bash", [join(root, "scripts", fixture.wired_script)], {
  stdio: "inherit",
  cwd: root,
});

console.log(`osr-linux-wired-mock-smoke: contract=${fixture.contract}`);
console.log(`wired=${fixture.wired_script}`);
console.log("osr-linux-wired-mock-smoke: ok");