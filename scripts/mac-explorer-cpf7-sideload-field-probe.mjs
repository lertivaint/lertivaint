#!/usr/bin/env node
/** CPF-7 program R3 — sideload saha sözleşmesi (CI-safe probe). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf7-extensions-r3-sideload-field-v1";
const templatePath = path.join(root, ".github/ISSUE_TEMPLATE/extensions-sideload-regression.yml");
const docPath = path.join(root, "docs/EXTENSIONS_SIDELOAD_SIGNATURE.md");
if (!fs.existsSync(templatePath)) {
  console.error("cpf7-sideload-field-probe: issue template missing");
  process.exit(1);
}
const template = fs.readFileSync(templatePath, "utf8");
for (const key of ["extension_id", "rules_sha256_hex", "shell_fix_wave"]) {
  if (!template.includes(key)) {
    console.error(`cpf7-sideload-field-probe: template missing ${key}`);
    process.exit(1);
  }
}
if (!fs.existsSync(docPath) || !fs.readFileSync(docPath, "utf8").includes("cpf7r2-sideload-v1")) {
  console.error("cpf7-sideload-field-probe: EXTENSIONS_SIDELOAD_SIGNATURE.md eksik");
  process.exit(1);
}
const sideloadReportUrl =
  "https://github.com/lertivaint/lertivaint/issues/new?template=extensions-sideload-regression.yml";
console.log(
  JSON.stringify({
    contract,
    issue_template: "extensions-sideload-regression.yml",
    sideload_report_url: sideloadReportUrl,
    extension_id: process.env.CPF7_SIDELOAD_EXTENSION_ID || "lertivaint.mvp-smoke",
    rules_sha256_hex: process.env.CPF7_SIDELOAD_RULES_SHA256 || "",
  }),
);