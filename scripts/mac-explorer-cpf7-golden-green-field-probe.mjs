#!/usr/bin/env node
/** CPF-7 program R4 — referans golden saha sözleşmesi (CI-safe probe). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf7-extensions-r4-golden-green-field-v1";
const goldenPath = path.join(root, "testdata/extensions/cpf7-reference-golden.json");
const manifestPath = path.join(root, "testdata/extensions/cpf7-reference-golden-manifests.json");
const referenceGoldenTarget = 5;
const raw = JSON.parse(fs.readFileSync(goldenPath, "utf8"));
const ids = raw.extension_ids;
if (!Array.isArray(ids) || ids.length !== referenceGoldenTarget) {
  console.error(
    `cpf7-golden-green-field-probe: katalog ${referenceGoldenTarget} id olmalı (got ${ids?.length ?? 0})`,
  );
  process.exit(1);
}
const manifests = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
const entries = manifests.entries ?? [];
if (entries.length !== referenceGoldenTarget) {
  console.error("cpf7-golden-green-field-probe: manifest index eksik");
  process.exit(1);
}
const fullMatrix =
  process.env.CPF7_GOLDEN_GREEN_FIELD_FULL_LIMIT === "1" ||
  process.env.CPF7_GOLDEN_GREEN_FIELD_FULL_LIMIT === "true";
const limit = fullMatrix
  ? referenceGoldenTarget
  : Number(process.env.CPF7_GOLDEN_GREEN_FIELD_ID_LIMIT || String(referenceGoldenTarget));
const id_limit = Math.min(Math.max(1, limit), ids.length);
if (fullMatrix && id_limit !== referenceGoldenTarget) {
  console.error("cpf7-golden-green-field-probe: tam matris 5/5 olmalı");
  process.exit(1);
}
const anchorIds = ["lertivaint.mvp-smoke", "lertivaint.policy-list"];
const anchorHits = anchorIds.filter((id) => ids.includes(id));
if (anchorHits.length < 2) {
  console.error("cpf7-golden-green-field-probe: builtin golden id eksik");
  process.exit(1);
}
console.log(
  JSON.stringify({
    contract,
    reference_golden_target: referenceGoldenTarget,
    reference_golden_id_count: ids.length,
    manifest_entry_count: entries.length,
    id_limit,
    golden_green_field_full: fullMatrix,
    anchor_ids_present: anchorHits,
    manifest_gate: "verify-cpf7r3-golden-green.mjs",
  }),
);