#!/usr/bin/env node
/** CPF-6 program R3 — WPT alt küme saha sözleşmesi (CI-safe probe). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf6-web-compat-r3-wpt-field-v1";
const manifestPath = path.join(root, "testdata/web-compat/cpf6-wpt-subset.json");
const manifest = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
const tests = manifest.tests;
if (!Array.isArray(tests) || tests.length < 5) {
  console.error("cpf6-wpt-field-probe: manifest yetersiz");
  process.exit(1);
}
const smoke = tests.filter((t) => t.tier === "smoke");
if (smoke.length < 3) {
  console.error("cpf6-wpt-field-probe: smoke tier yetersiz");
  process.exit(1);
}
const fullManifest =
  process.env.CPF6_WPT_FIELD_FULL_LIMIT === "1" ||
  process.env.CPF6_WPT_FIELD_FULL_LIMIT === "true";
const limit = fullManifest
  ? tests.length
  : Number(process.env.CPF6_WPT_FIELD_TEST_LIMIT || "5");
const test_limit = Math.min(Math.max(1, limit), tests.length);
const selected = tests.slice(0, test_limit).map((t) => t.id);
console.log(
  JSON.stringify({
    contract,
    test_limit,
    fixture_test_count: tests.length,
    smoke_tier_count: smoke.length,
    selected_test_ids: selected,
  }),
);