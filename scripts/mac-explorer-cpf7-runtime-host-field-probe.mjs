#!/usr/bin/env node
/** CPF-7 program R2 — runtime host saha probe (CI-safe). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf7-extensions-r2-runtime-host-field-v1";
const goldenPath = path.join(root, "testdata/extensions/cpf7-reference-golden.json");
const ids = JSON.parse(fs.readFileSync(goldenPath, "utf8")).extension_ids ?? [];
const mvpExtensionId = "lertivaint.mvp-smoke";
const productSmokeFieldFull =
  process.env.CPF7_RUNTIME_HOST_FIELD_PRODUCT_SMOKE === "1" ||
  process.env.CPF7_RUNTIME_HOST_FIELD_PRODUCT_SMOKE === "true";
if (!ids.includes(mvpExtensionId)) {
  console.error("cpf7-runtime-host-field-probe: mvp-smoke golden id eksik");
  process.exit(1);
}
const extLib = fs.readFileSync(
  path.join(root, "crates/lertiva-extensions/src/lib.rs"),
  "utf8",
);
const b10_test_count = (extLib.match(/\bfn b10_/g) || []).length;
const b10_floor = productSmokeFieldFull ? 3 : 1;
if (b10_test_count < b10_floor) {
  console.error("cpf7-runtime-host-field-probe: yetersiz b10 test");
  process.exit(1);
}
console.log(
  JSON.stringify({
    contract,
    mvp_extension_id: mvpExtensionId,
    b10_test_count,
    product_smoke_field_full: productSmokeFieldFull,
    product_smoke_script: "scripts/run-extensions-product-smoke.sh",
  }),
);