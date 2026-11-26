#!/usr/bin/env node
/** ADR-470 F2-GATE — KVKK arama taslak + UI disclosure parity. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const legal = path.join(root, "docs/legal/privacy-search-tr.md");
const trFtl = path.join(root, "apps/explorer-desktop/ui/locales/tr.ftl");
const enFtl = path.join(root, "apps/explorer-desktop/ui/locales/en.ftl");

for (const p of [legal, trFtl, enFtl]) {
  if (!fs.existsSync(p)) errors.push(`missing ${p}`);
}

const legalText = fs.readFileSync(legal, "utf8");
const tr = fs.readFileSync(trFtl, "utf8");
const en = fs.readFileSync(enFtl, "utf8");

const legalNeedles = [
  "avukat",
  "sorgu metni",
  "kapalı",
  "ADR-470",
  "FORM=LERTIVAINT",
  "ADR-471",
  "seçim",
];
for (const n of legalNeedles) {
  if (!legalText.toLowerCase().includes(n.toLowerCase())) {
    errors.push(`privacy-search-tr.md: missing phrase "${n}"`);
  }
}
if (legalText.match(/gelir.*aktif|canlı gelir açık/i)) {
  errors.push("privacy-search-tr.md: must not claim live revenue is active");
}

for (const [name, ftl] of [
  ["tr.ftl", tr],
  ["en.ftl", en],
]) {
  if (!ftl.includes("shell-settings-search-revenue-disclosure")) {
    errors.push(`${name}: search revenue disclosure missing`);
  }
  if (!ftl.includes("shell-settings-search-engine-hint")) {
    errors.push(`${name}: search engine hint missing`);
  }
  if (!ftl.includes("chrome-overflow-search-revenue-live")) {
    errors.push(`${name}: live revenue overflow ribbon missing`);
  }
}

const phases = fs.readFileSync(
  path.join(root, "docs/plan/search-provider-bing-implementation-phases.md"),
  "utf8",
);
if (!phases.includes("docs/legal/privacy-search-tr.md")) {
  errors.push("implementation-phases: legal path missing");
}

if (errors.length) {
  console.error(errors.join("\n"));
  process.exit(1);
}

console.log("verify-search-provider-f2-gate: ok");