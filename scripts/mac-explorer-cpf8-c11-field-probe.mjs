#!/usr/bin/env node
/** CPF-8 program R4 — C11 competitor bundle saha probe (CI-safe). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-devtools-r4-c11-field-v1";
const c11CompetitorFieldFull =
  process.env.CPF8_C11_FIELD_COMPETITOR_FULL === "1" ||
  process.env.CPF8_C11_FIELD_COMPETITOR_FULL === "true";
const docPath = path.join(root, "docs/DEVTOOLS_COMPETITOR_PARITY.md");
if (!fs.existsSync(docPath)) {
  console.error("cpf8-c11-field-probe: competitor parity doc missing");
  process.exit(1);
}
const doc = fs.readFileSync(docPath, "utf8");
if (!doc.includes("CPF-8") || !doc.includes("C11")) {
  console.error("cpf8-c11-field-probe: CPF-8/C11 note missing");
  process.exit(1);
}
const c11 = fs.readFileSync(path.join(root, "scripts/verify-c11-devtools-competitor.mjs"), "utf8");
if (!c11.includes("verify-b11-devtools-smoke.mjs")) {
  console.error("cpf8-c11-field-probe: C11 verify hook incomplete");
  process.exit(1);
}
if (c11CompetitorFieldFull && !c11.includes("verify-product-finish-pf11b-devtools.mjs")) {
  console.error("cpf8-c11-field-probe: tam bundle için PF11B smoke gerekli");
  process.exit(1);
}
console.log(
  JSON.stringify({
    contract,
    c11_smoke_script: "scripts/verify-c11-devtools-competitor.mjs",
    pf11b_smoke_script: "scripts/verify-product-finish-pf11b-devtools.mjs",
    competitor_doc: "docs/DEVTOOLS_COMPETITOR_PARITY.md",
    c11_competitor_field_full: c11CompetitorFieldFull,
  }),
);