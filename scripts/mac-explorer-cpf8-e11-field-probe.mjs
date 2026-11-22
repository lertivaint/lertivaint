#!/usr/bin/env node
/** CPF-8 program R3 — E11 + inspect fixture saha probe (CI-safe). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-devtools-r3-e11-field-v1";
const fixturePath = path.join(root, "testdata/devtools/cpf8-inspect-fixture.json");
if (!fs.existsSync(fixturePath)) {
  console.error("cpf8-e11-field-probe: inspect fixture missing");
  process.exit(1);
}
const fx = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
if (!fx.url || !fx.selector) {
  console.error("cpf8-e11-field-probe: inspect fixture incomplete");
  process.exit(1);
}
const adr = fs.readFileSync(path.join(root, "docs/adr/465-e11-devtools.md"), "utf8");
if (!adr.includes("verify-e11-devtools.mjs")) {
  console.error("cpf8-e11-field-probe: E11 ADR missing verify hook");
  process.exit(1);
}
console.log(
  JSON.stringify({
    contract,
    inspect_fixture_url: fx.url,
    inspect_fixture_selector: fx.selector,
    e11_smoke_script: "scripts/verify-e11-devtools.mjs",
  }),
);