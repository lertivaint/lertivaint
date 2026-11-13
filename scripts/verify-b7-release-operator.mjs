#!/usr/bin/env node
/**
 * A0.PD4 — operasyonel tag release checklist (secret’lar forge’da; kod doğrulaması).
 */
import { existsSync, readFileSync } from "node:fs";

for (const p of [
  "docs/PRODUCT_DEVELOPMENT_MERGE_A0.md",
  "docs/SIGNED_RELEASE.md",
  "docs/UPDATER.md",
  ".github/workflows/release.yml",
]) {
  if (!existsSync(p)) {
    console.error(`verify-b7-release-operator: missing ${p}`);
    process.exit(1);
  }
}

const merge = readFileSync("docs/PRODUCT_DEVELOPMENT_MERGE_A0.md", "utf8");
if (!merge.includes("A0.PD4") || !merge.includes("release.yml")) {
  console.error("verify-b7-release-operator: merge doc PD4");
  process.exit(1);
}

console.log("verify-b7-release-operator: ok (forge secrets + tag dispatch documented)");
