#!/usr/bin/env node
/** CPF-9 SP-4 — C13 competitor bundle saha probe (CI-safe). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf9-sync-c13-field-v1";
const c13CompetitorFieldFull =
  process.env.CPF9_C13_FIELD_COMPETITOR_FULL === "1" ||
  process.env.CPF9_C13_FIELD_COMPETITOR_FULL === "true";
const fixturePath = path.join(root, "testdata/sync/cpf9-c13-competitor-fixture.json");
if (!fs.existsSync(fixturePath)) {
  console.error("cpf9-c13-field-probe: competitor fixture missing");
  process.exit(1);
}
const fx = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
for (const key of [
  "competitor_doc",
  "c13_verify_script",
  "pf13_finish_script",
  "rust_gate_test",
]) {
  if (!fx[key]) {
    console.error(`cpf9-c13-field-probe: fixture missing ${key}`);
    process.exit(1);
  }
}
const docPath = path.join(root, fx.competitor_doc);
if (!fs.existsSync(docPath)) {
  console.error("cpf9-c13-field-probe: competitor parity doc missing");
  process.exit(1);
}
const doc = fs.readFileSync(docPath, "utf8");
if (!doc.includes("CPF-9") || !doc.includes("C13")) {
  console.error("cpf9-c13-field-probe: CPF-9/C13 note missing");
  process.exit(1);
}
const c13 = fs.readFileSync(path.join(root, fx.c13_verify_script), "utf8");
if (!c13.includes("verify-b13-sync-mvp.mjs")) {
  console.error("cpf9-c13-field-probe: C13 verify hook incomplete");
  process.exit(1);
}
if (c13CompetitorFieldFull && !c13.includes(fx.pf13_finish_script)) {
  console.error("cpf9-c13-field-probe: tam bundle için PF13 finish smoke gerekli");
  process.exit(1);
}
const syncRs = fs.readFileSync(path.join(root, "crates/lertiva-sync/src/lib.rs"), "utf8");
if (!syncRs.includes(fx.rust_gate_test)) {
  console.error("cpf9-c13-field-probe: rust competitor gate missing");
  process.exit(1);
}
console.log(
  JSON.stringify({
    contract,
    competitor_doc: fx.competitor_doc,
    c13_verify_script: fx.c13_verify_script,
    pf13_finish_script: fx.pf13_finish_script,
    rust_gate_test: fx.rust_gate_test,
    c13_competitor_field_full: c13CompetitorFieldFull,
  }),
);