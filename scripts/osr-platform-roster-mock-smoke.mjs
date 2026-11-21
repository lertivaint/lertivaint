#!/usr/bin/env node
/** CPF-2R-9 — üç platform OSR roster (PF04). */
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const fixture = JSON.parse(
  readFileSync(join(root, "testdata/osr/cpf2-osr-platform-roster-fixture.json"), "utf8"),
);
if (fixture.contract !== "cpf2-osr-platform-roster-v1") {
  console.error("osr-platform-roster-mock-smoke: FAIL contract");
  process.exit(1);
}

for (const rel of [
  "scripts/run-osr-macos-beta-smoke.sh",
  "scripts/run-osr-windows-beta-smoke.sh",
  "scripts/run-osr-e2e-wired-smoke.sh",
]) {
  if (!readFileSync(join(root, rel), "utf8")) {
    console.error(`osr-platform-roster-mock-smoke: missing ${rel}`);
    process.exit(1);
  }
}

execFileSync("node", [join(root, "scripts", fixture.pf04_verify)], {
  stdio: "inherit",
  cwd: root,
});

console.log(`osr-platform-roster-mock-smoke: contract=${fixture.contract}`);
console.log(`platforms=${fixture.platforms.join(",")}`);
console.log("osr-platform-roster-mock-smoke: ok");