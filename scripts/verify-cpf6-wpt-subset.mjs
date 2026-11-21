#!/usr/bin/env node
/** CPF-6R-3 — WPT alt küme manifest kapısı (tam WPT koşusu değil). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const min = 5;

const manifestPath = path.join(root, "testdata/web-compat/cpf6-wpt-subset.json");
const workflowPath = path.join(root, ".github/workflows/web-compat.yml");

if (!fs.existsSync(manifestPath)) {
  errors.push("cpf6-wpt-subset.json missing");
} else {
  const manifest = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
  if (!Array.isArray(manifest.tests) || manifest.tests.length < min) {
    errors.push(`WPT subset must have >= ${min} tests`);
  } else {
    for (const t of manifest.tests) {
      if (!t.id || !t.path || !["smoke", "weekly"].includes(t.tier)) {
        errors.push(`invalid wpt entry ${t?.id ?? "?"}`);
        break;
      }
    }
  }
}

if (!fs.existsSync(workflowPath)) {
  errors.push("web-compat.yml missing");
} else {
  const wf = fs.readFileSync(workflowPath, "utf8");
  if (!wf.includes("wpt-subset-gate")) {
    errors.push("web-compat.yml: wpt-subset-gate job missing");
  }
  if (!wf.includes("verify-cpf6-wpt-subset.mjs")) {
    errors.push("web-compat.yml must run verify-cpf6-wpt-subset.mjs");
  }
}

if (errors.length) {
  console.error("verify-cpf6-wpt-subset: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log("verify-cpf6-wpt-subset: ok");