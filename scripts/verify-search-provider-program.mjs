#!/usr/bin/env node
/** ADR-470 — izin öncesi “sorunsuz program” kapısı (F1–F6 + F4 prep). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");

const scripts = [
  "verify-search-provider-bing-pipeline.mjs",
  "verify-search-provider-surface-parity.mjs",
  "verify-search-provider-no-fake-pc.mjs",
  "verify-search-provider-metrics.mjs",
  "verify-search-provider-f2-gate.mjs",
  "verify-search-provider-f3b.mjs",
  "verify-search-provider-f5.mjs",
  "verify-search-provider-f6.mjs",
  "verify-search-provider-f4-prep.mjs",
];

for (const name of scripts) {
  const p = path.join(root, "scripts", name);
  if (!fs.existsSync(p)) {
    console.error(`missing ${name}`);
    process.exit(1);
  }
  console.log(`>> ${name}`);
  execSync(`node scripts/${name}`, { cwd: root, stdio: "inherit" });
}

const phases = fs.readFileSync(
  path.join(root, "docs/plan/search-provider-bing-implementation-phases.md"),
  "utf8",
);
if (!phases.includes("verify-search-provider-program.mjs")) {
  console.error("implementation-phases: program verify not linked");
  process.exit(1);
}
const signoff = path.join(root, "docs/runbooks/search-provider-pre-partner-signoff.md");
const adr472 = path.join(root, "docs/adr/472-search-provider-google-second-round.md");
if (!fs.existsSync(adr472)) {
  console.error("missing ADR-472");
  process.exit(1);
}
if (!fs.existsSync(signoff)) {
  console.error("missing pre-partner signoff runbook");
  process.exit(1);
}
if (!phases.includes("472-search-provider-google")) {
  console.error("implementation-phases: F7 ADR link missing");
  process.exit(1);
}

console.log("verify-search-provider-program: ok (pre-partner revenue GATE remains)");