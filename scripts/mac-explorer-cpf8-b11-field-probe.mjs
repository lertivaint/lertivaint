#!/usr/bin/env node
/** CPF-8 program R2 — B11 saha probe (CI-safe). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-devtools-r2-b11-field-v1";
const productSmokeFieldFull =
  process.env.CPF8_B11_FIELD_PRODUCT_SMOKE === "1" ||
  process.env.CPF8_B11_FIELD_PRODUCT_SMOKE === "true";
const devtoolsRs = fs.readFileSync(
  path.join(root, "crates/lertiva-core/src/devtools.rs"),
  "utf8",
);
const b11_test_count = (devtoolsRs.match(/\bfn b11_/g) || []).length;
if (b11_test_count < 2) {
  console.error("cpf8-b11-field-probe: yetersiz b11 test");
  process.exit(1);
}
const portMatch = devtoolsRs.match(/DEFAULT_DEVTOOLS_PORT:\s*u16\s*=\s*(\d+)/);
const default_devtools_port = portMatch ? Number(portMatch[1]) : 9222;
console.log(
  JSON.stringify({
    contract,
    default_devtools_port,
    b11_test_count,
    b11_product_smoke_field_full: productSmokeFieldFull,
    b11_smoke_script: "scripts/verify-b11-devtools-smoke.mjs",
    product_smoke_script: "scripts/run-devtools-product-smoke.sh",
  }),
);