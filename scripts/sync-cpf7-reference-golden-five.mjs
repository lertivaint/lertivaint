#!/usr/bin/env node
/**
 * CPF-7R-3 — cpf7-reference-golden.json ↔ manifest index tutarlılığı.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const goldenPath = path.join(root, "testdata/extensions/cpf7-reference-golden.json");
const indexPath = path.join(root, "testdata/extensions/cpf7-reference-golden-manifests.json");

const golden = JSON.parse(fs.readFileSync(goldenPath, "utf8"));
const index = JSON.parse(fs.readFileSync(indexPath, "utf8"));
const goldenIds = [...(golden.extension_ids ?? [])].sort();
const indexIds = [...(index.entries ?? []).map((e) => e.id)].sort();

if (goldenIds.length !== 5) {
  console.error("sync-cpf7-reference-golden-five: golden list must have 5 ids");
  process.exit(1);
}
if (indexIds.length !== 5) {
  console.error("sync-cpf7-reference-golden-five: manifest index must have 5 entries");
  process.exit(1);
}
for (let i = 0; i < 5; i++) {
  if (goldenIds[i] !== indexIds[i]) {
    console.error(`sync-cpf7-reference-golden-five: id mismatch ${goldenIds[i]} vs ${indexIds[i]}`);
    process.exit(1);
  }
}
for (const entry of index.entries ?? []) {
  const manifest = path.join(root, entry.manifest_path);
  if (!fs.existsSync(manifest)) {
    console.error(`sync-cpf7-reference-golden-five: missing ${entry.manifest_path}`);
    process.exit(1);
  }
  const parsed = JSON.parse(fs.readFileSync(manifest, "utf8"));
  if (parsed.id !== entry.id) {
    console.error(`sync-cpf7-reference-golden-five: manifest id ${parsed.id} != ${entry.id}`);
    process.exit(1);
  }
}

console.log("sync-cpf7-reference-golden-five: ok (5/5 manifests aligned)");