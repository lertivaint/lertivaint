#!/usr/bin/env node
/** CPF-1R-8 — Windows golden alt küme (≥10 URL) + B3 zinciri. */
import { readFileSync } from "node:fs";
import path from "node:path";
import { execSync } from "node:child_process";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const fixture = JSON.parse(
  readFileSync(
    path.join(root, "testdata/cef/cpf1-motor-windows-golden-fixture.json"),
    "utf8",
  ),
);
if (fixture.contract !== "cpf1-motor-windows-golden-v1") {
  console.error("cef-motor-windows-golden-smoke: FAIL contract");
  process.exit(1);
}

const golden = JSON.parse(
  readFileSync(path.join(root, fixture.source), "utf8"),
);
const urls = (golden.urls || []).slice(0, fixture.min_urls);
if (urls.length < fixture.min_urls) {
  console.error("cef-motor-windows-golden-smoke: FAIL golden url count");
  process.exit(1);
}

console.log(`cef-motor-windows-golden-smoke: contract=${fixture.contract}`);
console.log(`golden_subset=${urls.length}`);

try {
  execSync("node scripts/test-bundled-smoke-chain-nav.mjs", {
    cwd: root,
    stdio: "pipe",
  });
} catch (e) {
  console.error("cef-motor-windows-golden-smoke: FAIL");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

console.log("cef-motor-windows-golden-smoke: ok");