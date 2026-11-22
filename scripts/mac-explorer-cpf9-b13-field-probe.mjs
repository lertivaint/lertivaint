#!/usr/bin/env node
/** CPF-9 SP-2 — B13 round-trip saha probe (CI-safe). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf9-sync-b13-field-v1";
const roundtripFieldFull =
  process.env.CPF9_B13_FIELD_ROUNDTRIP_FULL === "1" ||
  process.env.CPF9_B13_FIELD_ROUNDTRIP_FULL === "true";
const fixturePath = path.join(root, "testdata/sync/cpf9-roundtrip-fixture.json");
if (!fs.existsSync(fixturePath)) {
  console.error("cpf9-b13-field-probe: roundtrip fixture missing");
  process.exit(1);
}
const fx = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
for (const key of ["profile_a", "profile_b", "expected_imported", "expected_on_b"]) {
  if (fx[key] === undefined || fx[key] === "") {
    console.error(`cpf9-b13-field-probe: fixture missing ${key}`);
    process.exit(1);
  }
}
if (roundtripFieldFull && Number(fx.expected_imported) < 1) {
  console.error("cpf9-b13-field-probe: tam round-trip için expected_imported gerekli");
  process.exit(1);
}
const b13 = fs.readFileSync(path.join(root, "scripts/verify-b13-sync-mvp.mjs"), "utf8");
if (!b13.includes("simulate_two_profile")) {
  console.error("cpf9-b13-field-probe: B13 verify hook incomplete");
  process.exit(1);
}
console.log(
  JSON.stringify({
    contract,
    roundtrip_profile_a: fx.profile_a,
    roundtrip_profile_b: fx.profile_b,
    expected_imported: fx.expected_imported,
    expected_on_b: fx.expected_on_b,
    b13_roundtrip_field_full: roundtripFieldFull,
    b13_smoke_script: "scripts/verify-b13-sync-mvp.mjs",
    roundtrip_fixture: "testdata/sync/cpf9-roundtrip-fixture.json",
  }),
);